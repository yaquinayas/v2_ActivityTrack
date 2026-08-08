use sqlx::{Postgres, Transaction};

pub struct SqlxActivityEventRepository<'tx, 'conn> {
    transaction: &'tx mut Transaction<'conn, Postgres>,
}

impl<'tx, 'conn> SqlxActivityEventRepository<'tx, 'conn> {

    pub fn new(
        transaction: &'tx mut Transaction<'conn, Postgres>,
    ) -> Self {
        Self { transaction }
    }
}