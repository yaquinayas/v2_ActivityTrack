use sqlx::{PgPool, Postgres, Transaction};

use crate::domain::activity::repository_error::RepositoryError;

pub struct PersistenceService {
    pool: PgPool,
}

impl PersistenceService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn begin_transaction(&self) -> Result<Transaction<'_, Postgres>, RepositoryError> {
        Ok(self.pool.begin().await?)
    }
}
