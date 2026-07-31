use sqlx::PgPool;

use crate::application::activity::repository::{
    ActivitySessionRepository,
    RepositoryError,
};

pub struct SqlxActivitySessionRepository {
    pool: PgPool,
}
//Constructor
impl SqlxActivitySessionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl ActivitySessionRepository
    for SqlxActivitySessionRepository
{
    fn find_by_id(...) -> ... {
        todo!()
    }

    fn insert(...) -> ... {
        todo!()
    }

    fn update(...) -> ... {
        todo!()
    }
}