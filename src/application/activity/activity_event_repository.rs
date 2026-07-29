use uuid::Uuid;

use super::errors::ApplicationError;
use crate::domain::activity::activity_event::ActivityEvent;

pub trait ActivityEventRepository {
    fn exists(
        &self,
        event_id: Uuid,
    ) -> Result<bool, ApplicationError>;

    fn save(
        &self,
        event: &ActivityEvent,
    ) -> Result<(), ApplicationError>;
}