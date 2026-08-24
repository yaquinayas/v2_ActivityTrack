use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::academic::academic_period_repository::{
        AcademicPeriodQuery, AcademicPeriodRepository, CreateAcademicPeriod, UpdateAcademicPeriod,
    },
    domain::{
        academic::academic_period::AcademicPeriod, activity::repository_error::RepositoryError,
    },
};

#[derive(sqlx::FromRow)]
struct AcademicPeriodRow {
    id: Uuid,
    code: String,
    label: String,
    academic_period_type_id: Uuid,
    start_date: NaiveDate,
    end_date: NaiveDate,
    active: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<AcademicPeriodRow> for AcademicPeriod {
    fn from(row: AcademicPeriodRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            label: row.label,
            academic_period_type_id: row.academic_period_type_id,
            start_date: row.start_date,
            end_date: row.end_date,
            active: row.active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub struct SqlxAcademicPeriodRepository {
    pool: PgPool,
}

impl SqlxAcademicPeriodRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn validate_active_type(&self, id: Uuid) -> Result<(), RepositoryError> {
        let active =
            sqlx::query_scalar::<_, bool>("SELECT active FROM academic_period_types WHERE id = $1")
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;

        match active {
            Some(true) => Ok(()),
            Some(false) => Err(RepositoryError::InactiveReference),
            None => Err(RepositoryError::NotFound),
        }
    }
}

const SELECT_COLUMNS: &str = r#"
    id, code, label, academic_period_type_id, start_date, end_date,
    active, created_at, updated_at
"#;

fn write_error(error: sqlx::Error) -> RepositoryError {
    match &error {
        sqlx::Error::Database(database_error)
            if database_error.code().as_deref() == Some("23505") =>
        {
            RepositoryError::DuplicateKey
        }
        sqlx::Error::Database(database_error)
            if database_error.code().as_deref() == Some("23503") =>
        {
            RepositoryError::EntityInUse
        }
        _ => RepositoryError::DatabaseError(error.to_string()),
    }
}

#[async_trait]
impl AcademicPeriodRepository for SqlxAcademicPeriodRepository {
    async fn list(
        &self,
        query: &AcademicPeriodQuery,
    ) -> Result<Vec<AcademicPeriod>, RepositoryError> {
        let sql = format!(
            r#"
            SELECT {SELECT_COLUMNS}
            FROM academic_periods
            WHERE ($1::boolean IS NULL OR active = $1)
              AND ($2::text IS NULL
                   OR code ILIKE '%' || $2 || '%'
                   OR label ILIKE '%' || $2 || '%')
            ORDER BY start_date DESC, LOWER(label), id
            LIMIT $3 OFFSET $4
            "#
        );
        let rows = sqlx::query_as::<_, AcademicPeriodRow>(&sql)
            .bind(query.active)
            .bind(query.search.as_deref())
            .bind(query.limit)
            .bind(query.offset)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(AcademicPeriod::from).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<AcademicPeriod>, RepositoryError> {
        let sql = format!("SELECT {SELECT_COLUMNS} FROM academic_periods WHERE id = $1");
        let row = sqlx::query_as::<_, AcademicPeriodRow>(&sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(AcademicPeriod::from))
    }

    async fn create(
        &self,
        command: &CreateAcademicPeriod,
    ) -> Result<AcademicPeriod, RepositoryError> {
        self.validate_active_type(command.academic_period_type_id)
            .await?;
        let sql = format!(
            r#"
            INSERT INTO academic_periods
                (code, label, academic_period_type_id, start_date, end_date)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING {SELECT_COLUMNS}
            "#
        );
        let row = sqlx::query_as::<_, AcademicPeriodRow>(&sql)
            .bind(&command.code)
            .bind(&command.label)
            .bind(command.academic_period_type_id)
            .bind(command.start_date)
            .bind(command.end_date)
            .fetch_one(&self.pool)
            .await
            .map_err(write_error)?;

        Ok(row.into())
    }

    async fn update(
        &self,
        id: Uuid,
        command: &UpdateAcademicPeriod,
    ) -> Result<AcademicPeriod, RepositoryError> {
        self.validate_active_type(command.academic_period_type_id)
            .await?;
        let sql = format!(
            r#"
            UPDATE academic_periods
            SET code = $2,
                label = $3,
                academic_period_type_id = $4,
                start_date = $5,
                end_date = $6,
                updated_at = NOW()
            WHERE id = $1
            RETURNING {SELECT_COLUMNS}
            "#
        );
        sqlx::query_as::<_, AcademicPeriodRow>(&sql)
            .bind(id)
            .bind(&command.code)
            .bind(&command.label)
            .bind(command.academic_period_type_id)
            .bind(command.start_date)
            .bind(command.end_date)
            .fetch_optional(&self.pool)
            .await
            .map_err(write_error)?
            .map(AcademicPeriod::from)
            .ok_or(RepositoryError::NotFound)
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<AcademicPeriod, RepositoryError> {
        if active {
            let period = self
                .find_by_id(id)
                .await?
                .ok_or(RepositoryError::NotFound)?;
            self.validate_active_type(period.academic_period_type_id)
                .await?;
        }

        let sql = format!(
            r#"
            UPDATE academic_periods
            SET active = $2, updated_at = NOW()
            WHERE id = $1
            RETURNING {SELECT_COLUMNS}
            "#
        );
        sqlx::query_as::<_, AcademicPeriodRow>(&sql)
            .bind(id)
            .bind(active)
            .fetch_optional(&self.pool)
            .await
            .map_err(write_error)?
            .map(AcademicPeriod::from)
            .ok_or(RepositoryError::NotFound)
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        let result = sqlx::query("DELETE FROM academic_periods WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(write_error)?;

        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }

        Ok(())
    }
}
