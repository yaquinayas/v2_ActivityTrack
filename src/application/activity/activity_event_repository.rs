use uuid::Uuid;


use crate::domain::activity::{
    activity_event::ActivityEvent,
    repository_error::RepositoryError,
};

pub trait ActivityEventRepository {
    fn exists(
        &self,
        event_id: Uuid,
    ) -> Result<bool, RepositoryError>;

    fn save(
        &self,
        event: &ActivityEvent,
    ) -> Result<(), RepositoryError>;

}

