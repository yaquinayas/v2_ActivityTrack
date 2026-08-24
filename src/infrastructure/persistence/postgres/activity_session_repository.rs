use async_trait::async_trait;
use sqlx::{PgConnection, Postgres, Transaction};
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::{
    application::activity::activity_session_repository::ActivitySessionRepository,
    domain::activity::activity_session::ActivitySession,
    domain::activity::repository_error::RepositoryError,
};

use crate::infrastructure::persistence::postgres::{
    activity_session_mapper::{segment_to_row, session_from_rows, session_to_row},
    models::{ActivitySegmentRow, ActivitySessionRow},
};

pub struct SqlxActivitySessionRepository<'tx, 'conn> {
    transaction: &'tx Mutex<Transaction<'conn, Postgres>>,
}

impl<'tx, 'conn> SqlxActivitySessionRepository<'tx, 'conn> {
    pub fn new(transaction: &'tx Mutex<Transaction<'conn, Postgres>>) -> Self {
        Self { transaction }
    }

    async fn insert_segments(
        tx: &mut PgConnection,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError> {
        for segment in &session.segments {
            let row = segment_to_row(session.id, segment);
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
                "#,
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

#[async_trait]
impl ActivitySessionRepository for SqlxActivitySessionRepository<'_, '_> {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ActivitySession>, RepositoryError> {
        let mut transaction = self.transaction.lock().await;

        let session_row = sqlx::query_as::<_, ActivitySessionRow>(
            r#"
            SELECT
                id,
                teacher_id,
                teaching_context_id,
                state,
                capture_mode,
                started_at,
                ended_at,
                total_duration_seconds,
                version,
                created_at,
                updated_at
            FROM activity_sessions
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&mut **transaction)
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
            "#,
        )
        .bind(id)
        .fetch_all(&mut **transaction)
        .await?;

        let session = session_from_rows(session_row, segment_rows)?;

        Ok(Some(session))
    }

    async fn insert(&mut self, session: &ActivitySession) -> Result<(), RepositoryError> {
        let row = session_to_row(session);

        let mut transaction = self.transaction.lock().await;

        sqlx::query(
            r#"
            INSERT INTO activity_sessions
            (
                id,
                teacher_id,
                teaching_context_id,
                state,
                capture_mode,
                started_at,
                ended_at,
                total_duration_seconds,
                version,
                created_at,
                updated_at
            )
            VALUES
            (
                $1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11
            )
            "#,
        )
        .bind(row.id)
        .bind(row.teacher_id)
        .bind(row.teaching_context_id)
        .bind(row.state)
        .bind(row.capture_mode)
        .bind(row.started_at)
        .bind(row.ended_at)
        .bind(row.total_duration_seconds)
        .bind(row.version)
        .bind(row.created_at)
        .bind(row.updated_at)
        .execute(&mut **transaction)
        .await?;

        Self::insert_segments(&mut **transaction, session).await?;

        Ok(())
    }

    async fn update(&mut self, session: &ActivitySession) -> Result<(), RepositoryError> {
        let row = session_to_row(session);
        let mut transaction = self.transaction.lock().await;

        sqlx::query(
            r#"
            UPDATE activity_sessions
            SET
                state = $2,
                capture_mode = $3,
                started_at = $4,
                ended_at = $5,
                total_duration_seconds = $6,
                version = $7,
                updated_at = $8
            WHERE id = $1
            "#,
        )
        .bind(row.id)
        .bind(row.state)
        .bind(row.capture_mode)
        .bind(row.started_at)
        .bind(row.ended_at)
        .bind(row.total_duration_seconds)
        .bind(row.version)
        .bind(row.updated_at)
        .execute(&mut **transaction)
        .await?;

        sqlx::query(
            r#"
            DELETE
            FROM activity_segments
            WHERE session_id = $1
            "#,
        )
        .bind(session.id)
        .execute(&mut **transaction)
        .await?;

        Self::insert_segments(&mut **transaction, session).await?;

        Ok(())
    }
}

impl From<sqlx::Error> for RepositoryError {
    fn from(error: sqlx::Error) -> Self {
        RepositoryError::DatabaseError(error.to_string())
    }
}
