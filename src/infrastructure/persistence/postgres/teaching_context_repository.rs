use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::academic::teaching_context_repository::{
        CreateTeachingContext, CurrentTeachingContext, CurrentTeachingContextCourse,
        CurrentTeachingContextGroup, CurrentTeachingContextPeriod, TeachingContextQuery,
        TeachingContextRepository,
    },
    domain::{
        academic::teaching_context::TeachingContext, activity::repository_error::RepositoryError,
    },
};

#[derive(sqlx::FromRow)]
struct TeachingContextRow {
    id: Uuid,
    teacher_id: Uuid,
    teacher_email: Option<String>,
    academic_period_id: Uuid,
    group_id: Uuid,
    active: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct CurrentTeachingContextRow {
    context_id: Uuid,
    period_id: Uuid,
    period_code: String,
    period_label: String,
    period_start_date: chrono::NaiveDate,
    period_end_date: chrono::NaiveDate,
    course_id: Uuid,
    course_code: String,
    course_name: String,
    group_id: Uuid,
    group_code: String,
    group_name: String,
}

impl From<CurrentTeachingContextRow> for CurrentTeachingContext {
    fn from(row: CurrentTeachingContextRow) -> Self {
        Self {
            id: row.context_id,
            period: CurrentTeachingContextPeriod {
                id: row.period_id,
                code: row.period_code,
                label: row.period_label,
                start_date: row.period_start_date,
                end_date: row.period_end_date,
            },
            course: CurrentTeachingContextCourse {
                id: row.course_id,
                code: row.course_code,
                name: row.course_name,
            },
            group: CurrentTeachingContextGroup {
                id: row.group_id,
                code: row.group_code,
                name: row.group_name,
            },
        }
    }
}

impl From<TeachingContextRow> for TeachingContext {
    fn from(row: TeachingContextRow) -> Self {
        Self {
            id: row.id,
            teacher_id: row.teacher_id,
            teacher_email: row.teacher_email,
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
    context.id, context.teacher_id, teacher.email AS teacher_email,
    context.academic_period_id, context.group_id,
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
            LEFT JOIN teachers AS teacher ON teacher.id = context.teacher_id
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
            "SELECT {SELECT_COLUMNS} FROM teaching_contexts AS context LEFT JOIN teachers AS teacher ON teacher.id = context.teacher_id WHERE context.id = $1"
        );
        let row = sqlx::query_as::<_, TeachingContextRow>(&sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(TeachingContext::from))
    }

    async fn list_current_by_teacher(
        &self,
        teacher_id: Uuid,
    ) -> Result<Vec<CurrentTeachingContext>, RepositoryError> {
        let rows = sqlx::query_as::<_, CurrentTeachingContextRow>(
            r#"
            SELECT context.id AS context_id,
                   period.id AS period_id, period.code AS period_code,
                   period.label AS period_label, period.start_date AS period_start_date,
                   period.end_date AS period_end_date,
                   course.id AS course_id, course.code AS course_code,
                   course.name AS course_name,
                   group_record.id AS group_id, group_record.code AS group_code,
                   group_record.name AS group_name
            FROM teaching_contexts AS context
            INNER JOIN academic_periods AS period
                ON period.id = context.academic_period_id
            INNER JOIN groups AS group_record ON group_record.id = context.group_id
            INNER JOIN courses AS course ON course.id = group_record.course_id
            WHERE context.teacher_id = $1
              AND context.active = TRUE
              AND period.active = TRUE
              AND group_record.active = TRUE
              AND course.active = TRUE
              AND CURRENT_DATE BETWEEN period.start_date AND period.end_date
            ORDER BY course.name, group_record.code, period.start_date, context.id
            "#,
        )
        .bind(teacher_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(CurrentTeachingContext::from).collect())
    }

    async fn create(
        &self,
        command: &CreateTeachingContext,
    ) -> Result<TeachingContext, RepositoryError> {
        self.validate_active_relations(command.academic_period_id, command.group_id)
            .await?;
        let id: Uuid = sqlx::query_scalar(
            r#"
            INSERT INTO teaching_contexts (teacher_id, academic_period_id, group_id)
            VALUES ($1, $2, $3)
            RETURNING id
            "#,
        )
        .bind(command.teacher_id)
        .bind(command.academic_period_id)
        .bind(command.group_id)
        .fetch_one(&self.pool)
        .await
        .map_err(write_error)?;
        self.find_by_id(id).await?.ok_or(RepositoryError::NotFound)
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
        let updated_id: Option<Uuid> = sqlx::query_scalar(
            r#"
            UPDATE teaching_contexts AS context
            SET active = $2, updated_at = NOW()
            WHERE context.id = $1
            RETURNING context.id
            "#,
        )
        .bind(id)
        .bind(active)
        .fetch_optional(&self.pool)
        .await
        .map_err(write_error)?;
        let updated_id = updated_id.ok_or(RepositoryError::NotFound)?;
        self.find_by_id(updated_id)
            .await?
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
