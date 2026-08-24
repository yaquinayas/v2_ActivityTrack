use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RepositoryError {
    #[error("Entity not found.")]
    NotFound,

    #[error("Duplicate key.")]
    DuplicateKey,

    #[error("Entity is referenced by historical records.")]
    EntityInUse,

    #[error("A related entity is inactive.")]
    InactiveReference,

    #[error("Concurrency conflict.")]
    ConcurrencyConflict,

    #[error("Unexpected repository error.")]
    Unexpected,

    /* #[error("Database error: {0}")]
        DatabaseError(#[from] sqlx::Error),  // Para errores de sqlx
    */
    #[error("Mapping error: {0}")]
    MappingError(String), // Para errores de mapeo

    #[error("DB error: {0}")]
    DatabaseError(String), // Para errores de mapeo
}
