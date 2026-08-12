use std::cell::RefCell;

use async_trait::async_trait;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    application::activity::activity_event_repository::ActivityEventRepository,
    domain::activity::{activity_event::ActivityEvent, repository_error::RepositoryError},
    infrastructure::persistence::postgres::activity_event_mapper::event_to_row,
};

pub struct SqlxActivityEventRepository<'tx, 'conn> {
    transaction: RefCell<&'tx mut Transaction<'conn, Postgres>>,
}

impl<'tx, 'conn> SqlxActivityEventRepository<'tx, 'conn> {
    pub fn new(transaction: &'tx mut Transaction<'conn, Postgres>) -> Self {
        Self {
            transaction: RefCell::new(transaction),
        }
    }
}

#[async_trait(?Send)]
impl<'tx, 'conn> ActivityEventRepository for SqlxActivityEventRepository<'tx, 'conn> {
    async fn exists(&self, event_id: Uuid) -> Result<bool, RepositoryError> {
        let mut transaction = self.transaction.borrow_mut();

        let exists = sqlx::query_scalar::<_, bool>(
            r#"
            SELECT EXISTS (
                SELECT 1
                FROM activity_events
                WHERE id = $1
            )
            "#,
        )
        .bind(event_id)
        .fetch_one(&mut ***transaction)
        .await?;

        Ok(exists)
    }

    async fn save(&self, event: &ActivityEvent) -> Result<(), RepositoryError> {
        let row = event_to_row(event);
        let mut transaction = self.transaction.borrow_mut();

        sqlx::query(
            r#"
            INSERT INTO activity_events
            (
                id,
                session_id,
                device_id,
                sequence_number,
                event_type,
                occurred_at,
                payload_json,
                metadata_json,
                created_at
            )
            VALUES
            (
                $1,$2,$3,$4,$5,$6,$7,$8,$9
            )
            "#,
        )
        .bind(row.id)
        .bind(row.session_id)
        .bind(row.device_id)
        .bind(row.sequence_number)
        .bind(row.event_type)
        .bind(row.occurred_at)
        .bind(row.payload_json)
        .bind(row.metadata_json)
        .bind(row.created_at)
        .execute(&mut ***transaction)
        .await?;

        Ok(())
    }
}
