use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::academic::activity_category_repository::{
        ActivityCategoryQuery, ActivityCategoryRepository, CreateActivityCategory,
        UpdateActivityCategory,
    },
    domain::{
        academic::activity_category::ActivityCategory, activity::repository_error::RepositoryError,
    },
};

#[derive(sqlx::FromRow)]
struct ActivityCategoryRow {
    id: Uuid,
    model_id: Uuid,
    code: String,
    name: String,
    sort_order: i32,
    active: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ActivityCategoryRow> for ActivityCategory {
    fn from(row: ActivityCategoryRow) -> Self {
        Self {
            id: row.id,
            model_id: row.model_id,
            code: row.code,
            name: row.name,
            sort_order: row.sort_order,
            active: row.active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub struct SqlxActivityCategoryRepository {
    pool: PgPool,
}

impl SqlxActivityCategoryRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn validate_active_model(&self, model_id: Uuid) -> Result<(), RepositoryError> {
        match sqlx::query_scalar::<_, bool>("SELECT active FROM pedagogical_models WHERE id = $1")
            .bind(model_id)
            .fetch_optional(&self.pool)
            .await?
        {
            Some(true) => Ok(()),
            Some(false) => Err(RepositoryError::InactiveReference),
            None => Err(RepositoryError::NotFound),
        }
    }
}

const SELECT_COLUMNS: &str = r#"
    category.id, category.model_id, category.code, category.name,
    category.sort_order, category.active, category.created_at, category.updated_at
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
        sqlx::Error::Database(database_error)
            if database_error.code().as_deref() == Some("23514") =>
        {
            RepositoryError::MappingError("sort_order must be greater than zero".to_string())
        }
        _ => RepositoryError::DatabaseError(error.to_string()),
    }
}

#[async_trait]
impl ActivityCategoryRepository for SqlxActivityCategoryRepository {
    async fn list(
        &self,
        query: &ActivityCategoryQuery,
    ) -> Result<Vec<ActivityCategory>, RepositoryError> {
        let sql = format!(
            r#"
            SELECT {SELECT_COLUMNS}
            FROM activity_categories AS category
            INNER JOIN pedagogical_models AS model ON model.id = category.model_id
            WHERE category.model_id = $1
              AND ($2::boolean IS NULL OR category.active = $2)
              AND ($3::text IS NULL
                   OR category.code ILIKE '%' || $3 || '%'
                   OR category.name ILIKE '%' || $3 || '%')
              AND ($4 = FALSE OR (category.active = TRUE AND model.active = TRUE))
            ORDER BY category.sort_order, LOWER(category.name), category.id
            LIMIT $5 OFFSET $6
            "#
        );
        let rows = sqlx::query_as::<_, ActivityCategoryRow>(&sql)
            .bind(query.model_id)
            .bind(query.active)
            .bind(query.search.as_deref())
            .bind(query.effective_only)
            .bind(query.limit)
            .bind(query.offset)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().map(ActivityCategory::from).collect())
    }

    async fn find_by_id(
        &self,
        id: Uuid,
        effective_only: bool,
    ) -> Result<Option<ActivityCategory>, RepositoryError> {
        let sql = format!(
            r#"
            SELECT {SELECT_COLUMNS}
            FROM activity_categories AS category
            INNER JOIN pedagogical_models AS model ON model.id = category.model_id
            WHERE category.id = $1
              AND ($2 = FALSE OR (category.active = TRUE AND model.active = TRUE))
            "#
        );
        let row = sqlx::query_as::<_, ActivityCategoryRow>(&sql)
            .bind(id)
            .bind(effective_only)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(ActivityCategory::from))
    }

    async fn create(
        &self,
        command: &CreateActivityCategory,
    ) -> Result<ActivityCategory, RepositoryError> {
        self.validate_active_model(command.model_id).await?;
        let sql = format!(
            r#"
            INSERT INTO activity_categories (model_id, code, name, sort_order)
            VALUES ($1, $2, $3, $4)
            RETURNING id, model_id, code, name, sort_order, active, created_at, updated_at
            "#
        );
        let row = sqlx::query_as::<_, ActivityCategoryRow>(&sql)
            .bind(command.model_id)
            .bind(&command.code)
            .bind(&command.name)
            .bind(command.sort_order)
            .fetch_one(&self.pool)
            .await
            .map_err(write_error)?;
        Ok(row.into())
    }

    async fn update(
        &self,
        id: Uuid,
        command: &UpdateActivityCategory,
    ) -> Result<ActivityCategory, RepositoryError> {
        let sql = format!(
            r#"
            UPDATE activity_categories AS category
            SET code = $2, name = $3, sort_order = $4, updated_at = NOW()
            WHERE category.id = $1
            RETURNING id, model_id, code, name, sort_order, active, created_at, updated_at
            "#
        );
        sqlx::query_as::<_, ActivityCategoryRow>(&sql)
            .bind(id)
            .bind(&command.code)
            .bind(&command.name)
            .bind(command.sort_order)
            .fetch_optional(&self.pool)
            .await
            .map_err(write_error)?
            .map(ActivityCategory::from)
            .ok_or(RepositoryError::NotFound)
    }

    async fn set_active(
        &self,
        id: Uuid,
        active: bool,
    ) -> Result<ActivityCategory, RepositoryError> {
        if active {
            let category = self
                .find_by_id(id, false)
                .await?
                .ok_or(RepositoryError::NotFound)?;
            self.validate_active_model(category.model_id).await?;
        }
        let sql = format!(
            r#"
            UPDATE activity_categories AS category
            SET active = $2, updated_at = NOW()
            WHERE category.id = $1
            RETURNING id, model_id, code, name, sort_order, active, created_at, updated_at
            "#
        );
        sqlx::query_as::<_, ActivityCategoryRow>(&sql)
            .bind(id)
            .bind(active)
            .fetch_optional(&self.pool)
            .await
            .map_err(write_error)?
            .map(ActivityCategory::from)
            .ok_or(RepositoryError::NotFound)
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        let result = sqlx::query("DELETE FROM activity_categories WHERE id = $1")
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
