use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::activity::repository::{
        ActivitySessionRepository,
        RepositoryError,
    },
    domain::activity::activity_session::ActivitySession,
};

pub struct SqlxActivitySessionRepository {
    pool: PgPool,
}

impl SqlxActivitySessionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl ActivitySessionRepository
    for SqlxActivitySessionRepository
{
    fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<ActivitySession>, RepositoryError> {
        todo!()
    }

    fn insert(
        &self,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError> {
        todo!()
    }

    fn update(
        &self,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError> {
        todo!()
    }
}