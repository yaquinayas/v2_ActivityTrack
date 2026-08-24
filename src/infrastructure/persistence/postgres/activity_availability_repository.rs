use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::academic::activity_availability_repository::{
        ActivityAvailabilityQuery, ActivityAvailabilityRepository, CreateActivityAvailability,
    },
    domain::{
        academic::activity_availability::ActivityAvailability,
        activity::repository_error::RepositoryError,
    },
};

#[derive(sqlx::FromRow)]
struct ActivityAvailabilityRow {
    id: Uuid,
    activity_id: Uuid,
    academic_period_id: Uuid,
    group_id: Uuid,
    active: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ActivityAvailabilityRow> for ActivityAvailability {
    fn from(row: ActivityAvailabilityRow) -> Self {
        Self {
            id: row.id,
            activity_id: row.activity_id,
            academic_period_id: row.academic_period_id,
            group_id: row.group_id,
            active: row.active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub struct SqlxActivityAvailabilityRepository {
    pool: PgPool,
}
impl SqlxActivityAvailabilityRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn validate_active_relations(
        &self,
        activity_id: Uuid,
        period_id: Uuid,
        group_id: Uuid,
    ) -> Result<(), RepositoryError> {
        let states = sqlx::query_as::<_, (bool, bool, bool, bool, bool, bool, bool)>(r#"
            SELECT activity.active, entry.active, category.active, model.active,
                   period.active, group_record.active, course.active
            FROM activity_definitions AS activity
            INNER JOIN activity_catalog_entries AS entry ON entry.activity_id = activity.id
            INNER JOIN activity_categories AS category ON category.id = entry.category_id AND category.model_id = entry.model_id
            INNER JOIN pedagogical_models AS model ON model.id = entry.model_id
            CROSS JOIN academic_periods AS period
            CROSS JOIN groups AS group_record
            INNER JOIN courses AS course ON course.id = group_record.course_id
            WHERE activity.id = $1 AND period.id = $2 AND group_record.id = $3
        "#).bind(activity_id).bind(period_id).bind(group_id).fetch_optional(&self.pool).await?;
        match states {
            Some((true, true, true, true, true, true, true)) => Ok(()),
            Some(_) => Err(RepositoryError::InactiveReference),
            None => Err(RepositoryError::NotFound),
        }
    }
}

const COLUMNS: &str = "availability.id, availability.activity_id, availability.academic_period_id, availability.group_id, availability.active, availability.created_at, availability.updated_at";

fn write_error(error: sqlx::Error) -> RepositoryError {
    match &error {
        sqlx::Error::Database(value) if value.code().as_deref() == Some("23505") => {
            RepositoryError::DuplicateKey
        }
        sqlx::Error::Database(value) if value.code().as_deref() == Some("23503") => {
            RepositoryError::EntityInUse
        }
        _ => RepositoryError::DatabaseError(error.to_string()),
    }
}

#[async_trait]
impl ActivityAvailabilityRepository for SqlxActivityAvailabilityRepository {
    async fn list(
        &self,
        query: &ActivityAvailabilityQuery,
    ) -> Result<Vec<ActivityAvailability>, RepositoryError> {
        let sql = format!(
            r#"
            SELECT {COLUMNS} FROM activity_availabilities AS availability
            INNER JOIN groups AS group_record ON group_record.id = availability.group_id
            WHERE ($1::uuid IS NULL OR availability.activity_id = $1)
              AND ($2::uuid IS NULL OR availability.academic_period_id = $2)
              AND ($3::uuid IS NULL OR group_record.course_id = $3)
              AND ($4::uuid IS NULL OR availability.group_id = $4)
              AND ($5::boolean IS NULL OR availability.active = $5)
            ORDER BY availability.created_at DESC, availability.id
            LIMIT $6 OFFSET $7
        "#
        );
        let rows = sqlx::query_as::<_, ActivityAvailabilityRow>(&sql)
            .bind(query.activity_id)
            .bind(query.academic_period_id)
            .bind(query.course_id)
            .bind(query.group_id)
            .bind(query.active)
            .bind(query.limit)
            .bind(query.offset)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().map(Into::into).collect())
    }
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ActivityAvailability>, RepositoryError> {
        let sql = format!(
            "SELECT {COLUMNS} FROM activity_availabilities AS availability WHERE availability.id = $1"
        );
        Ok(sqlx::query_as::<_, ActivityAvailabilityRow>(&sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?
            .map(Into::into))
    }
    async fn create(
        &self,
        command: &CreateActivityAvailability,
    ) -> Result<ActivityAvailability, RepositoryError> {
        self.validate_active_relations(
            command.activity_id,
            command.academic_period_id,
            command.group_id,
        )
        .await?;
        let row = sqlx::query_as::<_, ActivityAvailabilityRow>(
            r#"
            INSERT INTO activity_availabilities (activity_id, academic_period_id, group_id)
            VALUES ($1, $2, $3)
            RETURNING id, activity_id, academic_period_id, group_id, active, created_at, updated_at
        "#,
        )
        .bind(command.activity_id)
        .bind(command.academic_period_id)
        .bind(command.group_id)
        .fetch_one(&self.pool)
        .await
        .map_err(write_error)?;
        Ok(row.into())
    }
    async fn set_active(
        &self,
        id: Uuid,
        active: bool,
    ) -> Result<ActivityAvailability, RepositoryError> {
        if active {
            let value = self
                .find_by_id(id)
                .await?
                .ok_or(RepositoryError::NotFound)?;
            self.validate_active_relations(
                value.activity_id,
                value.academic_period_id,
                value.group_id,
            )
            .await?;
        }
        sqlx::query_as::<_, ActivityAvailabilityRow>(
            r#"
            UPDATE activity_availabilities SET active = $2, updated_at = NOW() WHERE id = $1
            RETURNING id, activity_id, academic_period_id, group_id, active, created_at, updated_at
        "#,
        )
        .bind(id)
        .bind(active)
        .fetch_optional(&self.pool)
        .await
        .map_err(write_error)?
        .map(Into::into)
        .ok_or(RepositoryError::NotFound)
    }
    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        let result = sqlx::query("DELETE FROM activity_availabilities WHERE id = $1")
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
