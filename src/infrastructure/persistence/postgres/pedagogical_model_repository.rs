use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::academic::pedagogical_model_repository::{
        CreatePedagogicalModel, PedagogicalModelQuery, PedagogicalModelRepository,
        UpdatePedagogicalModel,
    },
    domain::{
        academic::pedagogical_model::PedagogicalModel, activity::repository_error::RepositoryError,
    },
};

#[derive(sqlx::FromRow)]
struct PedagogicalModelRow {
    id: Uuid,
    code: String,
    name: String,
    active: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<PedagogicalModelRow> for PedagogicalModel {
    fn from(row: PedagogicalModelRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            active: row.active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub struct SqlxPedagogicalModelRepository {
    pool: PgPool,
}

impl SqlxPedagogicalModelRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

const SELECT_COLUMNS: &str = "id, code, name, active, created_at, updated_at";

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
impl PedagogicalModelRepository for SqlxPedagogicalModelRepository {
    async fn list(
        &self,
        query: &PedagogicalModelQuery,
    ) -> Result<Vec<PedagogicalModel>, RepositoryError> {
        let sql = format!(
            r#"
            SELECT {SELECT_COLUMNS}
            FROM pedagogical_models
            WHERE ($1::boolean IS NULL OR active = $1)
              AND ($2::text IS NULL
                   OR code ILIKE '%' || $2 || '%'
                   OR name ILIKE '%' || $2 || '%')
            ORDER BY LOWER(name), id
            LIMIT $3 OFFSET $4
            "#
        );
        let rows = sqlx::query_as::<_, PedagogicalModelRow>(&sql)
            .bind(query.active)
            .bind(query.search.as_deref())
            .bind(query.limit)
            .bind(query.offset)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().map(PedagogicalModel::from).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<PedagogicalModel>, RepositoryError> {
        let sql = format!("SELECT {SELECT_COLUMNS} FROM pedagogical_models WHERE id = $1");
        let row = sqlx::query_as::<_, PedagogicalModelRow>(&sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(PedagogicalModel::from))
    }

    async fn create(
        &self,
        command: &CreatePedagogicalModel,
    ) -> Result<PedagogicalModel, RepositoryError> {
        let sql = format!(
            "INSERT INTO pedagogical_models (code, name) VALUES ($1, $2) RETURNING {SELECT_COLUMNS}"
        );
        let row = sqlx::query_as::<_, PedagogicalModelRow>(&sql)
            .bind(&command.code)
            .bind(&command.name)
            .fetch_one(&self.pool)
            .await
            .map_err(write_error)?;
        Ok(row.into())
    }

    async fn update(
        &self,
        id: Uuid,
        command: &UpdatePedagogicalModel,
    ) -> Result<PedagogicalModel, RepositoryError> {
        let sql = format!(
            "UPDATE pedagogical_models SET code = $2, name = $3, updated_at = NOW() WHERE id = $1 RETURNING {SELECT_COLUMNS}"
        );
        sqlx::query_as::<_, PedagogicalModelRow>(&sql)
            .bind(id)
            .bind(&command.code)
            .bind(&command.name)
            .fetch_optional(&self.pool)
            .await
            .map_err(write_error)?
            .map(PedagogicalModel::from)
            .ok_or(RepositoryError::NotFound)
    }

    async fn set_active(
        &self,
        id: Uuid,
        active: bool,
    ) -> Result<PedagogicalModel, RepositoryError> {
        let sql = format!(
            "UPDATE pedagogical_models SET active = $2, updated_at = NOW() WHERE id = $1 RETURNING {SELECT_COLUMNS}"
        );
        sqlx::query_as::<_, PedagogicalModelRow>(&sql)
            .bind(id)
            .bind(active)
            .fetch_optional(&self.pool)
            .await
            .map_err(write_error)?
            .map(PedagogicalModel::from)
            .ok_or(RepositoryError::NotFound)
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        let result = sqlx::query("DELETE FROM pedagogical_models WHERE id = $1")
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
