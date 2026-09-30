use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::teacher_repository::TeacherRepository,
    domain::{activity::repository_error::RepositoryError, teacher::Teacher},
};

#[derive(sqlx::FromRow)]
struct TeacherRow {
    id: Uuid,
    email: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<TeacherRow> for Teacher {
    fn from(row: TeacherRow) -> Self {
        Self {
            id: row.id,
            email: row.email,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub struct SqlxTeacherRepository {
    pool: PgPool,
}

impl SqlxTeacherRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn write_error(error: sqlx::Error) -> RepositoryError {
    match &error {
        sqlx::Error::Database(database_error)
            if database_error.code().as_deref() == Some("23505") =>
        {
            RepositoryError::DuplicateKey
        }
        _ => RepositoryError::DatabaseError(error.to_string()),
    }
}

#[async_trait]
impl TeacherRepository for SqlxTeacherRepository {
    async fn list(&self) -> Result<Vec<Teacher>, RepositoryError> {
        let rows = sqlx::query_as::<_, TeacherRow>(
            r#"
            SELECT id, email, created_at, updated_at
            FROM teachers
            ORDER BY LOWER(email), id
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(Teacher::from).collect())
    }

    async fn upsert(&self, id: Uuid, email: &str) -> Result<Teacher, RepositoryError> {
        let row = sqlx::query_as::<_, TeacherRow>(
            r#"
            INSERT INTO teachers (id, email)
            VALUES ($1, $2)
            ON CONFLICT (id) DO UPDATE
            SET email = EXCLUDED.email,
                updated_at = CASE
                    WHEN teachers.email IS DISTINCT FROM EXCLUDED.email THEN NOW()
                    ELSE teachers.updated_at
                END
            RETURNING id, email, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(email)
        .fetch_one(&self.pool)
        .await
        .map_err(write_error)?;

        Ok(row.into())
    }
}
