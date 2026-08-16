//forms depende de una abstracción, no de jwt, pem, rs256
use crate::domain::auth::AuthUser;

#[derive(Debug)]
pub enum AuthError {
    InvalidToken,
    Expired,
    Forbidden,
}

pub trait TokenValidator: Send + Sync {
    fn validate(&self, token: &str) -> Result<AuthUser, AuthError>;
}