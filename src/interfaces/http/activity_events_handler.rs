use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::{
    application::{activity::errors::ApplicationError, auth::AuthError},
    interfaces::http::activity_events_dto::{
        ProcessActivityEventsRequestDto, ProcessActivityEventsResponseDto,
    },
    interfaces::http::router::AppState,
    presentation::middleware::auth::AuthExtractor,
};

pub async fn process_activity_events(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    Json(dto): Json<ProcessActivityEventsRequestDto>,
) -> Result<(StatusCode, Json<ProcessActivityEventsResponseDto>), ActivityEventsHttpError> {
    if !user.has_permission(&state.teacher_permission_id)
        && !user.has_permission(&state.admin_permission_id)
    {
        return Err(ActivityEventsHttpError::Auth(AuthError::Forbidden));
    }

    let response = state
        .service
        .process_activity_events(dto.into_request(user.user_id))
        .await?;

    Ok((StatusCode::OK, Json(response.into())))
}

pub enum ActivityEventsHttpError {
    Application(ApplicationError),
    Auth(AuthError),
}

#[derive(Serialize)]
struct ErrorResponseDto {
    error: String,
}

impl From<ApplicationError> for ActivityEventsHttpError {
    fn from(error: ApplicationError) -> Self {
        Self::Application(error)
    }
}

impl IntoResponse for ActivityEventsHttpError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Application(ApplicationError::Domain(error)) => {
                (StatusCode::BAD_REQUEST, error.to_string())
            }
            Self::Application(ApplicationError::EmptyBatch) => (
                StatusCode::BAD_REQUEST,
                ApplicationError::EmptyBatch.to_string(),
            ),
            Self::Application(ApplicationError::SessionNotFound) => (
                StatusCode::NOT_FOUND,
                ApplicationError::SessionNotFound.to_string(),
            ),
            Self::Application(ApplicationError::Repository(_)) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error.".to_string(),
            ),
            Self::Auth(error) => (StatusCode::FORBIDDEN, error.to_string()),
        };

        (status, Json(ErrorResponseDto { error: message })).into_response()
    }
}
