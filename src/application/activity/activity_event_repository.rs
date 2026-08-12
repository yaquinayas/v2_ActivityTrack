use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::activity::{activity_event::ActivityEvent, repository_error::RepositoryError};
#[async_trait]
pub trait ActivityEventRepository {
    async fn exists(&self, event_id: Uuid) -> Result<bool, RepositoryError>;

    async fn save(&self, event: &ActivityEvent) -> Result<(), RepositoryError>;
}
