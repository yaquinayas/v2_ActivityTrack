use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::activity::activity_definition_repository::{
        ActivityDefinitionQuery, ActivityDefinitionRepository, ContextualActivityCategory,
        ContextualActivityDefinition, ContextualActivityDefinitionQuery, ContextualActivityModel,
        CreateActivityDefinition, UpdateActivityDefinition,
    },
    domain::activity::{
        activity_definition::ActivityDefinition, repository_error::RepositoryError,
    },
};

#[derive(sqlx::FromRow)]
struct ActivityDefinitionRow {
    id: Uuid,
    code: String,
    name: String,
    description: Option<String>,
    active: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct ContextualActivityDefinitionRow {
    id: Uuid,
    code: String,
    name: String,
    description: Option<String>,
    active: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    model_id: Uuid,
    model_code: String,
    model_name: String,
    category_id: Uuid,
    category_code: String,
    category_name: String,
    category_sort_order: i32,
}

impl From<ContextualActivityDefinitionRow> for ContextualActivityDefinition {
    fn from(row: ContextualActivityDefinitionRow) -> Self {
        Self {
            definition: ActivityDefinition {
                id: row.id,
                code: row.code,
                name: row.name,
                description: row.description,
                active: row.active,
                created_at: row.created_at,
                updated_at: row.updated_at,
            },
            model: ContextualActivityModel {
                id: row.model_id,
                code: row.model_code,
                name: row.model_name,
            },
            category: ContextualActivityCategory {
                id: row.category_id,
                code: row.category_code,
                name: row.category_name,
                sort_order: row.category_sort_order,
            },
        }
    }
}

impl From<ActivityDefinitionRow> for ActivityDefinition {
    fn from(row: ActivityDefinitionRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            description: row.description,
            active: row.active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub struct SqlxActivityDefinitionRepository {
    pool: PgPool,
}

impl SqlxActivityDefinitionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

const SELECT_COLUMNS: &str = r#"
    id, code, name, description, active, created_at, updated_at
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
impl ActivityDefinitionRepository for SqlxActivityDefinitionRepository {
    async fn list(
        &self,
        query: &ActivityDefinitionQuery,
    ) -> Result<Vec<ActivityDefinition>, RepositoryError> {
        let sql = format!(
            r#"
            SELECT {SELECT_COLUMNS}
            FROM activity_definitions
            WHERE ($1::boolean IS NULL OR active = $1)
              AND ($2::text IS NULL
                   OR code ILIKE '%' || $2 || '%'
                   OR name ILIKE '%' || $2 || '%')
            ORDER BY LOWER(name), id
            LIMIT $3 OFFSET $4
            "#
        );
        let rows = sqlx::query_as::<_, ActivityDefinitionRow>(&sql)
            .bind(query.active)
            .bind(query.search.as_deref())
            .bind(query.limit)
            .bind(query.offset)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(ActivityDefinition::from).collect())
    }

    async fn list_contextual(
        &self,
        query: &ContextualActivityDefinitionQuery,
    ) -> Result<Vec<ContextualActivityDefinition>, RepositoryError> {
        let rows = sqlx::query_as::<_, ContextualActivityDefinitionRow>(
            r#"
            SELECT activity.id, activity.code, activity.name, activity.description,
                   activity.active, activity.created_at, activity.updated_at,
                   model.id AS model_id, model.code AS model_code, model.name AS model_name,
                   category.id AS category_id, category.code AS category_code,
                   category.name AS category_name,
                   category.sort_order AS category_sort_order
            FROM teaching_contexts AS context
            INNER JOIN academic_periods AS period
                ON period.id = context.academic_period_id
            INNER JOIN groups AS group_record ON group_record.id = context.group_id
            INNER JOIN courses AS course ON course.id = group_record.course_id
            INNER JOIN activity_availabilities AS availability
                ON availability.academic_period_id = context.academic_period_id
               AND availability.group_id = context.group_id
            INNER JOIN activity_definitions AS activity
                ON activity.id = availability.activity_id
            INNER JOIN activity_catalog_entries AS entry
                ON entry.activity_id = activity.id
            INNER JOIN activity_categories AS category
                ON category.id = entry.category_id AND category.model_id = entry.model_id
            INNER JOIN pedagogical_models AS model ON model.id = entry.model_id
            WHERE context.id = $1
              AND ($2::uuid IS NULL OR category.id = $2)
              AND ($3::text IS NULL
                   OR activity.code ILIKE '%' || $3 || '%'
                   OR activity.name ILIKE '%' || $3 || '%')
              AND context.active = TRUE
              AND period.active = TRUE
              AND group_record.active = TRUE
              AND course.active = TRUE
              AND availability.active = TRUE
              AND activity.active = TRUE
              AND entry.active = TRUE
              AND category.active = TRUE
              AND model.active = TRUE
            ORDER BY category.sort_order, LOWER(activity.name), activity.id
            LIMIT $4 OFFSET $5
            "#,
        )
        .bind(query.teaching_context_id)
        .bind(query.category_id)
        .bind(query.search.as_deref())
        .bind(query.limit)
        .bind(query.offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<ActivityDefinition>, RepositoryError> {
        let sql = format!("SELECT {SELECT_COLUMNS} FROM activity_definitions WHERE id = $1");
        let row = sqlx::query_as::<_, ActivityDefinitionRow>(&sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(row.map(ActivityDefinition::from))
    }

    async fn create(
        &self,
        command: &CreateActivityDefinition,
    ) -> Result<ActivityDefinition, RepositoryError> {
        let sql = format!(
            r#"
            INSERT INTO activity_definitions (code, name, description)
            VALUES ($1, $2, $3)
            RETURNING {SELECT_COLUMNS}
            "#
        );
        let row = sqlx::query_as::<_, ActivityDefinitionRow>(&sql)
            .bind(&command.code)
            .bind(&command.name)
            .bind(&command.description)
            .fetch_one(&self.pool)
            .await
            .map_err(write_error)?;

        Ok(row.into())
    }

    async fn update(
        &self,
        id: Uuid,
        command: &UpdateActivityDefinition,
    ) -> Result<ActivityDefinition, RepositoryError> {
        let sql = format!(
            r#"
            UPDATE activity_definitions
            SET code = $2, name = $3, description = $4, updated_at = NOW()
            WHERE id = $1
            RETURNING {SELECT_COLUMNS}
            "#
        );
        sqlx::query_as::<_, ActivityDefinitionRow>(&sql)
            .bind(id)
            .bind(&command.code)
            .bind(&command.name)
            .bind(&command.description)
            .fetch_optional(&self.pool)
            .await
            .map_err(write_error)?
            .map(ActivityDefinition::from)
            .ok_or(RepositoryError::NotFound)
    }

    async fn set_active(
        &self,
        id: Uuid,
        active: bool,
    ) -> Result<ActivityDefinition, RepositoryError> {
        let sql = format!(
            r#"
            UPDATE activity_definitions
            SET active = $2, updated_at = NOW()
            WHERE id = $1
            RETURNING {SELECT_COLUMNS}
            "#
        );
        sqlx::query_as::<_, ActivityDefinitionRow>(&sql)
            .bind(id)
            .bind(active)
            .fetch_optional(&self.pool)
            .await
            .map_err(write_error)?
            .map(ActivityDefinition::from)
            .ok_or(RepositoryError::NotFound)
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        let result = sqlx::query("DELETE FROM activity_definitions WHERE id = $1")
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
