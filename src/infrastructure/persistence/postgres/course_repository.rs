use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::academic::course_repository::{
        CourseQuery, CourseRepository, CreateCourse, UpdateCourse,
    },
    domain::{academic::course::Course, activity::repository_error::RepositoryError},
};

#[derive(sqlx::FromRow)]
struct CourseRow {
    id: Uuid,
    code: String,
    name: String,
    active: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<CourseRow> for Course {
    fn from(row: CourseRow) -> Self {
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

pub struct SqlxCourseRepository {
    pool: PgPool,
}

impl SqlxCourseRepository {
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
impl CourseRepository for SqlxCourseRepository {
    async fn list(&self, query: &CourseQuery) -> Result<Vec<Course>, RepositoryError> {
        let sql = format!(
            r#"
            SELECT {SELECT_COLUMNS}
            FROM courses
            WHERE ($1::boolean IS NULL OR active = $1)
              AND ($2::text IS NULL
                   OR code ILIKE '%' || $2 || '%'
                   OR name ILIKE '%' || $2 || '%')
            ORDER BY LOWER(name), id
            LIMIT $3 OFFSET $4
            "#
        );
        let rows = sqlx::query_as::<_, CourseRow>(&sql)
            .bind(query.active)
            .bind(query.search.as_deref())
            .bind(query.limit)
            .bind(query.offset)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(Course::from).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Course>, RepositoryError> {
        let sql = format!("SELECT {SELECT_COLUMNS} FROM courses WHERE id = $1");
        let row = sqlx::query_as::<_, CourseRow>(&sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(Course::from))
    }

    async fn create(&self, command: &CreateCourse) -> Result<Course, RepositoryError> {
        let sql =
            format!("INSERT INTO courses (code, name) VALUES ($1, $2) RETURNING {SELECT_COLUMNS}");
        let row = sqlx::query_as::<_, CourseRow>(&sql)
            .bind(&command.code)
            .bind(&command.name)
            .fetch_one(&self.pool)
            .await
            .map_err(write_error)?;
        Ok(row.into())
    }

    async fn update(&self, id: Uuid, command: &UpdateCourse) -> Result<Course, RepositoryError> {
        let sql = format!(
            r#"
            UPDATE courses
            SET code = $2, name = $3, updated_at = NOW()
            WHERE id = $1
            RETURNING {SELECT_COLUMNS}
            "#
        );
        sqlx::query_as::<_, CourseRow>(&sql)
            .bind(id)
            .bind(&command.code)
            .bind(&command.name)
            .fetch_optional(&self.pool)
            .await
            .map_err(write_error)?
            .map(Course::from)
            .ok_or(RepositoryError::NotFound)
    }

    async fn set_active(&self, id: Uuid, active: bool) -> Result<Course, RepositoryError> {
        let sql = format!(
            r#"
            UPDATE courses
            SET active = $2, updated_at = NOW()
            WHERE id = $1
            RETURNING {SELECT_COLUMNS}
            "#
        );
        sqlx::query_as::<_, CourseRow>(&sql)
            .bind(id)
            .bind(active)
            .fetch_optional(&self.pool)
            .await
            .map_err(write_error)?
            .map(Course::from)
            .ok_or(RepositoryError::NotFound)
    }

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError> {
        let result = sqlx::query("DELETE FROM courses WHERE id = $1")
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
