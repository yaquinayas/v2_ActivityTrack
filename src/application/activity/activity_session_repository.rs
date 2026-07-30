use uuid::Uuid;

use crate::domain::activity::{
    activity_session::ActivitySession,
    repository_error::RepositoryError,
};

pub trait ActivitySessionRepository {
    fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<ActivitySession>, RepositoryError>;

    fn insert(
        &self,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError>;

    fn update(
        &self,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError>;

}

