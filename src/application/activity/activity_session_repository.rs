use uuid::Uuid;

use super::errors::ApplicationError;
use crate::domain::activity::activity_session::ActivitySession;

pub trait ActivitySessionRepository {
    fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<ActivitySession>, ApplicationError>;

    fn insert(
        &self,
        session: &ActivitySession,
    ) -> Result<(), ApplicationError>;

    fn update(
        &self,
        session: &ActivitySession,
    ) -> Result<(), ApplicationError>;
}