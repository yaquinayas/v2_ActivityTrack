use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::academic::teaching_context_repository::{
        CreateTeachingContext, TeachingContextQuery, TeachingContextRepository,
    },
    domain::{
        academic::teaching_context::TeachingContext, activity::repository_error::RepositoryError,
    },
};

#[derive(sqlx::FromRow)]
struct TeachingContextRow {
    id: Uuid,
    teacher_id: Uuid,
    academic_period_id: Uuid,
    group_id: Uuid,
    active: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<TeachingContextRow> for TeachingContext {
    fn from(row: TeachingContextRow) -> Self {
        Self {
            id: row.id,
            teacher_id: row.teacher_id,
            academic_period_id: row.academic_period_id,
            group_id: row.group_id,
            active: row.active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub struct SqlxTeachingContextRepository {
    pool: PgPool,
}

impl SqlxTeachingContextRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn validate_active_relations(
        &self,
        academic_period_id: Uuid,
        group_id: Uuid,
    ) -> Result<(), RepositoryError> {
        let states = sqlx::query_as::<_, (bool, bool, bool)>(
            r#"
            SELECT period.active, group_record.active, course.active
            FROM academic_periods AS period
            CROSS JOIN groups AS group_record
            INNER JOIN courses AS course ON course.id = group_record.course_id
            WHERE period.id = $1 AND group_record.id = $2
            "#,
        )
        .bind(academic_period_id)
        .bind(group_id)
        .fetch_optional(&self.pool)
        .await?;

        match states {
            Some((true, true, true)) => Ok(()),
            Some(_) => Err(RepositoryError::InactiveReference),
            None => Err(RepositoryError::NotFound),
        }
    }
}

const SELECT_COLUMNS: &str = r#"
    context.id, context.teacher_id, context.academic_period_id, context.group_id,
    context.active, context.created_at, context.updated_at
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
impl TeachingContextRepository for SqlxTeachingContextRepository {
    async fn list(
        &self,
        query: &TeachingContextQuery,
    ) -> Result<Vec<TeachingContext>, RepositoryError> {
        let sql = format!(
            r#"
            SELECT {SELECT_COLUMNS}
            FROM teaching_contexts AS context
            INNER JOIN groups AS group_record ON group_record.id = context.group_id
            WHERE ($1::uuid IS NULL OR context.teacher_id = $1)
              AND ($2::uuid IS NULL OR context.academic_period_id = $2)
              AND ($3::uuid IS NULL OR group_record.course_id = $3)
              AND ($4::uuid IS NULL OR context.group_id = $4)
              AND ($5::boolean IS NULL OR context.active = $5)
            ORDER BY context.created_at DESC, context.id
            LIMIT $6 OFFSET $7
            "#
        );
        let rows = sqlx::query_as::<_, TeachingContextRow>(&sql)
            .bind(query.teacher_id)
            .bind(query.academic_period_id)
            .bind(query.course_id)
            .bind(query.group_id)
            .bind(query.active)
            .bind(query.limit)
            .bind(query.offset)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().map(TeachingContext::from).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<TeachingContext>, RepositoryError> {
        let sql = format!(
            "SELECT {SELECT_COLUMNS} FROM teaching_contexts AS context WHERE context.id = $1"
        );
        let row = sqlx::query_as::<_, TeachingContextRow>(&sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(TeachingContext::from))
    }

    async fn create(
        &self,
        command: &CreateTeachingContext,
    ) -> Result<TeachingContext, RepositoryError> {
        self.validate_active_relations(command.academic_period_id, command.group_id)
            .await?;
        let sql = format!(
            r#"
            INSERT INTO teaching_contexts (teacher_id, academic_period_id, group_id)
            VALUES ($1, $2, $3)
            RETURNING id, teacher_id, academic_period_id, group_id,
                      active, created_at, updated_at
            "#
        );
        let row = sqlx::query_as::<_, TeachingContextRow>(&sql)
            .bind(command.teacher_id)
            .bind(command.academic_period_id)
            .bind(command.group_id)
            .fetch_one(&self.pool)
            .await
            .map_err(write_error)?;
        Ok(row.into())
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<TeachingContext, RepositoryError> {
        if active {
            let context = self
                .find_by_id(id)
                .await?
                .ok_or(RepositoryError::NotFound)?;
            self.validate_active_relations(context.academic_period_id, context.group_id)
                .await?;
        }
        let sql = format!(
            r#"
            UPDATE teaching_contexts AS context
            SET active = $2, updated_at = NOW()
            WHERE context.id = $1
            RETURNING context.id, context.teacher_id, context.academic_period_id,
                      context.group_id, context.active, context.created_at,
                      context.updated_at
            "#
        );
        sqlx::query_as::<_, TeachingContextRow>(&sql)
            .bind(id)
            .bind(active)
            .fetch_optional(&self.pool)
            .await
            .map_err(write_error)?
            .map(TeachingContext::from)
            .ok_or(RepositoryError::NotFound)
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        let result = sqlx::query("DELETE FROM teaching_contexts WHERE id = $1")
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
