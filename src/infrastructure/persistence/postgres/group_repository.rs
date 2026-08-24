use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::academic::group_repository::{
        CreateGroup, GroupQuery, GroupRepository, UpdateGroup,
    },
    domain::{academic::group::Group, activity::repository_error::RepositoryError},
};

#[derive(sqlx::FromRow)]
struct GroupRow {
    id: Uuid,
    course_id: Uuid,
    code: String,
    name: String,
    active: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<GroupRow> for Group {
    fn from(row: GroupRow) -> Self {
        Self {
            id: row.id,
            course_id: row.course_id,
            code: row.code,
            name: row.name,
            active: row.active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub struct SqlxGroupRepository {
    pool: PgPool,
}

impl SqlxGroupRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn validate_active_course(&self, id: Uuid) -> Result<(), RepositoryError> {
        let active = sqlx::query_scalar::<_, bool>("SELECT active FROM courses WHERE id = $1")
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

const SELECT_COLUMNS: &str = "id, course_id, code, name, active, created_at, updated_at";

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
impl GroupRepository for SqlxGroupRepository {
    async fn list(&self, query: &GroupQuery) -> Result<Vec<Group>, RepositoryError> {
        let sql = format!(
            r#"
            SELECT {SELECT_COLUMNS}
            FROM groups
            WHERE course_id = $1
              AND ($2::boolean IS NULL OR active = $2)
              AND ($3::text IS NULL
                   OR code ILIKE '%' || $3 || '%'
                   OR name ILIKE '%' || $3 || '%')
            ORDER BY LOWER(code), LOWER(name), id
            LIMIT $4 OFFSET $5
            "#
        );
        let rows = sqlx::query_as::<_, GroupRow>(&sql)
            .bind(query.course_id)
            .bind(query.active)
            .bind(query.search.as_deref())
            .bind(query.limit)
            .bind(query.offset)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows.into_iter().map(Group::from).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Group>, RepositoryError> {
        let sql = format!("SELECT {SELECT_COLUMNS} FROM groups WHERE id = $1");
        let row = sqlx::query_as::<_, GroupRow>(&sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(Group::from))
    }

    async fn create(&self, command: &CreateGroup) -> Result<Group, RepositoryError> {
        self.validate_active_course(command.course_id).await?;
        let sql = format!(
            r#"
            INSERT INTO groups (course_id, code, name)
            VALUES ($1, $2, $3)
            RETURNING {SELECT_COLUMNS}
            "#
        );
        let row = sqlx::query_as::<_, GroupRow>(&sql)
            .bind(command.course_id)
            .bind(&command.code)
            .bind(&command.name)
            .fetch_one(&self.pool)
            .await
            .map_err(write_error)?;
        Ok(row.into())
    }

    async fn update(&self, id: Uuid, command: &UpdateGroup) -> Result<Group, RepositoryError> {
        let group = self
            .find_by_id(id)
            .await?
            .ok_or(RepositoryError::NotFound)?;
        self.validate_active_course(group.course_id).await?;
        let sql = format!(
            r#"
            UPDATE groups
            SET code = $2, name = $3, updated_at = NOW()
            WHERE id = $1
            RETURNING {SELECT_COLUMNS}
            "#
        );
        sqlx::query_as::<_, GroupRow>(&sql)
            .bind(id)
            .bind(&command.code)
            .bind(&command.name)
            .fetch_optional(&self.pool)
            .await
            .map_err(write_error)?
            .map(Group::from)
            .ok_or(RepositoryError::NotFound)
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<Group, RepositoryError> {
        if active {
            let group = self
                .find_by_id(id)
                .await?
                .ok_or(RepositoryError::NotFound)?;
            self.validate_active_course(group.course_id).await?;
        }
        let sql = format!(
            r#"
            UPDATE groups
            SET active = $2, updated_at = NOW()
            WHERE id = $1
            RETURNING {SELECT_COLUMNS}
            "#
        );
        sqlx::query_as::<_, GroupRow>(&sql)
            .bind(id)
            .bind(active)
            .fetch_optional(&self.pool)
            .await
            .map_err(write_error)?
            .map(Group::from)
            .ok_or(RepositoryError::NotFound)
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        let result = sqlx::query("DELETE FROM groups WHERE id = $1")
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
