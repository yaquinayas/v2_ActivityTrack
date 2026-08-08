use uuid::Uuid;
use async_trait::async_trait;

use crate::domain::activity::{
    activity_session::ActivitySession,
    repository_error::RepositoryError,
};

#[async_trait(?Send)]
pub trait ActivitySessionRepository {
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<ActivitySession>, RepositoryError>;

    async fn insert(
        &mut self,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError>;

    async fn update(
        &mut self,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError>;

}

