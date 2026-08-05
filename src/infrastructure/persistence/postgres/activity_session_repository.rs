use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::activity::activity_session_repository::{
        ActivitySessionRepository,     
    },
    domain::activity::repository_error::RepositoryError,
    domain::activity::activity_session::ActivitySession,
};

pub struct SqlxActivitySessionRepository {
    pool: PgPool,
}

impl SqlxActivitySessionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl ActivitySessionRepository
    for SqlxActivitySessionRepository
{
    fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<ActivitySession>, RepositoryError> {
        let session_row = sqlx::query_as::<_, ActivitySessionRow>(
            r#"
            SELECT
                id,
                teacher_id,
                state,
                started_at,
                ended_at,
                total_duration_seconds,
                version,
                created_at,
                updated_at
            FROM activity_sessions
            WHERE id = $1
            "#
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        let Some(session_row) = session_row else {
            return Ok(None);
        };

        let segment_rows = sqlx::query_as::<_, ActivitySegmentRow>(
            r#"
            SELECT
                id,
                session_id,
                activity_definition_id,
                started_at,
                ended_at,
                notes,
                version,
                created_at,
                updated_at
            FROM activity_segments
            WHERE session_id = $1
            ORDER BY started_at
            "#
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?;

        let session = session_from_rows(
            session_row,
            segment_rows,
        )?;

        Ok(Some(session))
    }

    fn insert(
        &self,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError> {
        todo!()
    }

    fn update(
        &self,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError> {
        todo!()
    }
}

impl From<sqlx::Error> for RepositoryError {
    fn from(error: sqlx::Error) -> Self {
        RepositoryError::DatabaseError(error.to_string())
    }
}