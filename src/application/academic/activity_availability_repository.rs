use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{
    academic::activity_availability::ActivityAvailability,
    activity::repository_error::RepositoryError,
};

pub struct ActivityAvailabilityQuery {
    pub activity_id: Option<Uuid>,
    pub academic_period_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
    pub active: Option<bool>,
    pub limit: i64,
    pub offset: i64,
}

pub struct CreateActivityAvailability {
    pub activity_id: Uuid,
    pub academic_period_id: Uuid,
    pub group_id: Uuid,
}

#[async_trait]
pub trait ActivityAvailabilityRepository {
    async fn list(
        &self,
        query: &ActivityAvailabilityQuery,
    ) -> Result<Vec<ActivityAvailability>, RepositoryError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ActivityAvailability>, RepositoryError>;
    async fn create(
        &self,
        command: &CreateActivityAvailability,
    ) -> Result<ActivityAvailability, RepositoryError>;
    async fn set_active(
        &self,
        id: Uuid,
        active: bool,
    ) -> Result<ActivityAvailability, RepositoryError>;
    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}
