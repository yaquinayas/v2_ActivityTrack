use thiserror::Error;

use crate::domain::activity::{
    errors::ActivityDomainError,
    repository_error::RepositoryError,
};

#[derive(Debug, Error, PartialEq)]
pub enum ApplicationError {
    #[error(transparent)]
    Domain(#[from] ActivityDomainError),

    #[error("Activity session not found.")]
    SessionNotFound,

    /* para que el operador ? siga funcionando se creo
    el archivo repository_errors en el dominio y se 
    transforme automáticamente el error
    -> el sistema usa impl con la marca from
    */
    #[error(transparent)]
    Repository(#[from] RepositoryError),

    #[error("The batch does not contain events.")]
    EmptyBatch,
}
