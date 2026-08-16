use std::sync::Arc;

use axum::{
    Json,
    extract::{FromRef, FromRequestParts},
    http::{StatusCode, header::AUTHORIZATION, request::Parts},
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::{
    application::auth::{AuthError, TokenValidator},
    domain::auth::AuthUser,
};

pub struct AuthExtractor(pub AuthUser);

impl<S> FromRequestParts<S> for AuthExtractor
where
    S: Send + Sync,
    Arc<dyn TokenValidator>: FromRef<S>,
{
    type Rejection = AuthRejection;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let validator = Arc::<dyn TokenValidator>::from_ref(state);
        let authorization = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|header| header.to_str().ok())
            .ok_or(AuthRejection(AuthError::InvalidToken))?;
        let token = authorization
            .strip_prefix("Bearer ")
            .filter(|token| !token.is_empty())
            .ok_or(AuthRejection(AuthError::InvalidToken))?;

        validator
            .validate(token)
            .map(AuthExtractor)
            .map_err(AuthRejection)
    }
}

pub struct AuthRejection(pub AuthError);

#[derive(Serialize)]
struct AuthErrorResponse {
    error: String,
}

impl IntoResponse for AuthRejection {
    fn into_response(self) -> Response {
        let status = match self.0 {
            AuthError::Forbidden => StatusCode::FORBIDDEN,
            AuthError::InvalidToken | AuthError::Expired => StatusCode::UNAUTHORIZED,
        };

        (
            status,
            Json(AuthErrorResponse {
                error: self.0.to_string(),
            }),
        )
            .into_response()
    }
}
