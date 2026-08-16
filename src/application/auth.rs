use crate::domain::auth::AuthUser;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AuthError {
    #[error("Invalid authentication token.")]
    InvalidToken,

    #[error("Authentication token has expired.")]
    Expired,

    #[error("The authenticated user does not have the required permission.")]
    Forbidden,
}

pub trait TokenValidator: Send + Sync {
    fn validate(&self, token: &str) -> Result<AuthUser, AuthError>;
}
