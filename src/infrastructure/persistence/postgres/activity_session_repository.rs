use async_trait::async_trait;
use sqlx::{
    PgPool,
    PgConnection,
    Postgres,
    Transaction,
};
use uuid::Uuid;


use crate::{
    application::activity::activity_session_repository::{
        ActivitySessionRepository,     
    },
    domain::activity::repository_error::RepositoryError,
    domain::activity::activity_session::ActivitySession,
};

use crate::infrastructure::persistence::postgres::{
    activity_session_mapper::{
        session_from_rows,
        segment_to_row,
        session_to_row,
    },
    models::{
        ActivitySegmentRow,
        ActivitySessionRow,
    },
};

pub struct SqlxActivitySessionRepository {
    pool: PgPool,
}

impl SqlxActivitySessionRepository {
    pub fn new(
        pool: PgPool,
    ) -> Self {
        Self { pool }
    }

    async fn insert_segments(
        tx: &mut PgConnection,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError>{
        for segment in &session.segments {
            let row = segment_to_row(
                session.id,
                segment,
            );
            sqlx::query(
                r#"
                INSERT INTO activity_segments
                (
                    id,
                    session_id,
                    activity_definition_id,
                    started_at,
                    ended_at,
                    notes,
                    version,
                    created_at,
                    updated_at
                )
                VALUES
                (
                    $1,$2,$3,$4,$5,$6,$7,$8,$9
                )
                "#
            )
            .bind(row.id)
            .bind(row.session_id)
            .bind(row.activity_definition_id)
            .bind(row.started_at)
            .bind(row.ended_at)
            .bind(row.notes)
            .bind(row.version)
            .bind(row.created_at)
            .bind(row.updated_at)
            .execute(&mut *tx)
            .await?;
        }
        Ok(())
    }
}

#[async_trait(?Send)]
impl ActivitySessionRepository
    for SqlxActivitySessionRepository
{
    async fn find_by_id(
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

    async fn insert(
        &mut self,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError> {
        let row = session_to_row(session);

        let mut tx = self.pool.begin().await?;
        sqlx::query(
            r#"
            INSERT INTO activity_sessions
            (
                id,
                teacher_id,
                state,
                started_at,
                ended_at,
                total_duration_seconds,
                version,
                created_at,
                updated_at
            )
            VALUES
            (
                $1,$2,$3,$4,$5,$6,$7,$8,$9
            )
            "#
        )
        .bind(row.id)
        .bind(row.teacher_id)
        .bind(row.state)
        .bind(row.started_at)
        .bind(row.ended_at)
        .bind(row.total_duration_seconds)
        .bind(row.version)
        .bind(row.created_at)
        .bind(row.updated_at)
        .execute(&mut *tx)
        .await?;
        


        Self::insert_segments(
            &mut *tx, 
            session,
        ).await?;

        tx.commit().await?;

        Ok(())
    }

    async fn update(
        &mut self,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError> {

        let mut tx = self.pool.begin().await?;

        let row = session_to_row(session);

        sqlx::query(
            r#"
            UPDATE activity_sessions
            SET
                state = $2,
                started_at = $3,
                ended_at = $4,
                total_duration_seconds = $5,
                version = $6,
                updated_at = $7
            WHERE id = $1
            "#
        )
        .bind(row.id)
        .bind(row.state)
        .bind(row.started_at)
        .bind(row.ended_at)
        .bind(row.total_duration_seconds)
        .bind(row.version)
        .bind(row.updated_at)
        .execute(&mut *tx)
        .await?;

        let result = sqlx::query(
            r#"
            DELETE
            FROM activity_segments
            WHERE session_id = $1
            "#
        )
        .bind(session.id)
        .execute(&mut *tx)
        .await?;

        Self::insert_segments(
            &mut *tx, 
            session,
        ).await?;

        tx.commit().await?;

        
        Ok(())
    }

    
}

impl From<sqlx::Error> for RepositoryError {
    fn from(error: sqlx::Error) -> Self {
        RepositoryError::DatabaseError(error.to_string())
    }
}

