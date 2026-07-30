use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RepositoryError {

    #[error("Entity not found.")]
    NotFound,

    #[error("Duplicate key.")]
    DuplicateKey,

    #[error("Concurrency conflict.")]
    ConcurrencyConflict,

    #[error("Unexpected repository error.")]
    Unexpected,

}