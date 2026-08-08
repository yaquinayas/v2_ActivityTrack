use sqlx::PgPool;

pub struct PersistenceService {
    pool: PgPool,
}