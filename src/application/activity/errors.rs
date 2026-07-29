use thiserror::Error;

use crate::domain::activity::errors::ActivityDomainError;

#[derive(Debug, Error)]
pub enum ApplicationError {
    #[error(transparent)]
    Domain(#[from] ActivityDomainError),

    #[error("Activity session not found.")]
    SessionNotFound,

    #[error("Repository error: {0}")]
    Repository(String),

    #[error("The batch does not contain events.")]
    EmptyBatch,
}