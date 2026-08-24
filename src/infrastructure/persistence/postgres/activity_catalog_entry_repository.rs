use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::academic::activity_catalog_entry_repository::{
        ActivityCatalogEntryActivity, ActivityCatalogEntryCategory, ActivityCatalogEntryDetail,
        ActivityCatalogEntryModel, ActivityCatalogEntryQuery, ActivityCatalogEntryRepository,
        CreateActivityCatalogEntry,
    },
    domain::{
        academic::activity_catalog_entry::ActivityCatalogEntry,
        activity::repository_error::RepositoryError,
    },
};

#[derive(sqlx::FromRow)]
struct ActivityCatalogEntryRow {
    id: Uuid,
    activity_id: Uuid,
    model_id: Uuid,
    category_id: Uuid,
    active: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    activity_code: String,
    activity_name: String,
    model_code: String,
    model_name: String,
    category_code: String,
    category_name: String,
    category_sort_order: i32,
}

impl From<ActivityCatalogEntryRow> for ActivityCatalogEntryDetail {
    fn from(row: ActivityCatalogEntryRow) -> Self {
        Self {
            entry: ActivityCatalogEntry {
                id: row.id,
                activity_id: row.activity_id,
                model_id: row.model_id,
                category_id: row.category_id,
                active: row.active,
                created_at: row.created_at,
                updated_at: row.updated_at,
            },
            activity: ActivityCatalogEntryActivity {
                id: row.activity_id,
                code: row.activity_code,
                name: row.activity_name,
            },
            model: ActivityCatalogEntryModel {
                id: row.model_id,
                code: row.model_code,
                name: row.model_name,
            },
            category: ActivityCatalogEntryCategory {
                id: row.category_id,
                code: row.category_code,
                name: row.category_name,
                sort_order: row.category_sort_order,
            },
        }
    }
}

pub struct SqlxActivityCatalogEntryRepository {
    pool: PgPool,
}

impl SqlxActivityCatalogEntryRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn validate_active_relations(
        &self,
        activity_id: Uuid,
        model_id: Uuid,
        category_id: Uuid,
    ) -> Result<(), RepositoryError> {
        let states = sqlx::query_as::<_, (bool, bool, bool)>(
            r#"
            SELECT activity.active, model.active, category.active
            FROM activity_definitions AS activity
            CROSS JOIN pedagogical_models AS model
            INNER JOIN activity_categories AS category
                ON category.model_id = model.id AND category.id = $3
            WHERE activity.id = $1 AND model.id = $2
            "#,
        )
        .bind(activity_id)
        .bind(model_id)
        .bind(category_id)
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
    entry.id, entry.activity_id, entry.model_id, entry.category_id,
    entry.active, entry.created_at, entry.updated_at,
    activity.code AS activity_code, activity.name AS activity_name,
    model.code AS model_code, model.name AS model_name,
    category.code AS category_code, category.name AS category_name,
    category.sort_order AS category_sort_order
"#;

const FROM_JOINS: &str = r#"
    FROM activity_catalog_entries AS entry
    INNER JOIN activity_definitions AS activity ON activity.id = entry.activity_id
    INNER JOIN pedagogical_models AS model ON model.id = entry.model_id
    INNER JOIN activity_categories AS category
        ON category.id = entry.category_id AND category.model_id = entry.model_id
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
impl ActivityCatalogEntryRepository for SqlxActivityCatalogEntryRepository {
    async fn list(
        &self,
        query: &ActivityCatalogEntryQuery,
    ) -> Result<Vec<ActivityCatalogEntryDetail>, RepositoryError> {
        let sql = format!(
            r#"
            SELECT {SELECT_COLUMNS}
            {FROM_JOINS}
            WHERE ($1::uuid IS NULL OR entry.activity_id = $1)
              AND ($2::uuid IS NULL OR entry.model_id = $2)
              AND ($3::uuid IS NULL OR entry.category_id = $3)
              AND ($4::boolean IS NULL OR entry.active = $4)
              AND ($5::text IS NULL
                   OR activity.code ILIKE '%' || $5 || '%'
                   OR activity.name ILIKE '%' || $5 || '%')
              AND ($6 = FALSE OR (
                    entry.active = TRUE AND activity.active = TRUE
                    AND model.active = TRUE AND category.active = TRUE))
            ORDER BY LOWER(activity.name), entry.id
            LIMIT $7 OFFSET $8
            "#
        );
        let rows = sqlx::query_as::<_, ActivityCatalogEntryRow>(&sql)
            .bind(query.activity_id)
            .bind(query.model_id)
            .bind(query.category_id)
            .bind(query.active)
            .bind(query.search.as_deref())
            .bind(query.effective_only)
            .bind(query.limit)
            .bind(query.offset)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows
            .into_iter()
            .map(ActivityCatalogEntryDetail::from)
            .collect())
    }

    async fn find_by_id(
        &self,
        id: Uuid,
        effective_only: bool,
    ) -> Result<Option<ActivityCatalogEntryDetail>, RepositoryError> {
        let sql = format!(
            r#"
            SELECT {SELECT_COLUMNS}
            {FROM_JOINS}
            WHERE entry.id = $1
              AND ($2 = FALSE OR (
                    entry.active = TRUE AND activity.active = TRUE
                    AND model.active = TRUE AND category.active = TRUE))
            "#
        );
        let row = sqlx::query_as::<_, ActivityCatalogEntryRow>(&sql)
            .bind(id)
            .bind(effective_only)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(ActivityCatalogEntryDetail::from))
    }

    async fn create(
        &self,
        command: &CreateActivityCatalogEntry,
    ) -> Result<ActivityCatalogEntryDetail, RepositoryError> {
        self.validate_active_relations(command.activity_id, command.model_id, command.category_id)
            .await?;
        let id: Uuid = sqlx::query_scalar(
            r#"
            INSERT INTO activity_catalog_entries (activity_id, model_id, category_id)
            VALUES ($1, $2, $3)
            RETURNING id
            "#,
        )
        .bind(command.activity_id)
        .bind(command.model_id)
        .bind(command.category_id)
        .fetch_one(&self.pool)
        .await
        .map_err(write_error)?;
        self.find_by_id(id, false)
            .await?
            .ok_or(RepositoryError::NotFound)
    }

    async fn set_active(
        &self,
        id: Uuid,
        active: bool,
    ) -> Result<ActivityCatalogEntryDetail, RepositoryError> {
        if active {
            let detail = self
                .find_by_id(id, false)
                .await?
                .ok_or(RepositoryError::NotFound)?;
            self.validate_active_relations(
                detail.entry.activity_id,
                detail.entry.model_id,
                detail.entry.category_id,
            )
            .await?;
        }
        let result = sqlx::query(
            "UPDATE activity_catalog_entries SET active = $2, updated_at = NOW() WHERE id = $1",
        )
        .bind(id)
        .bind(active)
        .execute(&self.pool)
        .await
        .map_err(write_error)?;
        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }
        self.find_by_id(id, false)
            .await?
            .ok_or(RepositoryError::NotFound)
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        let result = sqlx::query("DELETE FROM activity_catalog_entries WHERE id = $1")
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
