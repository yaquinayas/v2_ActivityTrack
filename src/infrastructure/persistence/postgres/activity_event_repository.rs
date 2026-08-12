use async_trait::async_trait;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    application::activity::activity_event_repository::ActivityEventRepository,
    domain::activity::{
        activity_event::ActivityEvent,
        repository_error::RepositoryError,
    },
};

pub struct SqlxActivityEventRepository<'tx, 'conn> {
    transaction: &'tx mut Transaction<'conn, Postgres>,
}

impl<'tx, 'conn> SqlxActivityEventRepository<'tx, 'conn> {

    pub fn new(
        transaction: &'tx mut Transaction<'conn, Postgres>,
    ) -> Self {
        Self { transaction }
    }
}

#[async_trait(?Send)]
impl<'tx, 'conn> ActivityEventRepository
    for SqlxActivityEventRepository<'tx, 'conn>
{
    async fn exists(
        &self,
        event_id: Uuid,
    ) -> Result<bool, RepositoryError> {
        // implementación
        todo!()
    }

    async fn save(
        &self,
        event: &ActivityEvent,
    ) -> Result<(), RepositoryError> {
        // implementación
        todo!()
    }
}