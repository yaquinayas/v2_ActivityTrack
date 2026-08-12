use std::sync::Arc;

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::{
    application::activity::errors::ApplicationError,
    infrastructure::persistence::postgres::persistence_service::PersistenceService,
    interfaces::http::activity_events_dto::{
        ProcessActivityEventsRequestDto, ProcessActivityEventsResponseDto,
    },
};

pub async fn process_activity_events(
    State(service): State<Arc<PersistenceService>>,
    Json(dto): Json<ProcessActivityEventsRequestDto>,
) -> Result<(StatusCode, Json<ProcessActivityEventsResponseDto>), ActivityEventsHttpError> {
    let response = service.process_activity_events(dto.into()).await?;

    Ok((StatusCode::OK, Json(response.into())))
}

pub struct ActivityEventsHttpError(ApplicationError);

#[derive(Serialize)]
struct ErrorResponseDto {
    error: String,
}

impl From<ApplicationError> for ActivityEventsHttpError {
    fn from(error: ApplicationError) -> Self {
        Self(error)
    }
}

impl IntoResponse for ActivityEventsHttpError {
    fn into_response(self) -> Response {
        let status = match &self.0 {
            ApplicationError::Domain(_) | ApplicationError::EmptyBatch => StatusCode::BAD_REQUEST,
            ApplicationError::SessionNotFound => StatusCode::NOT_FOUND,
            ApplicationError::Repository(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        let message = match self.0 {
            ApplicationError::Repository(_) => "Internal server error.".to_string(),
            error => error.to_string(),
        };

        (status, Json(ErrorResponseDto { error: message })).into_response()
    }
}
