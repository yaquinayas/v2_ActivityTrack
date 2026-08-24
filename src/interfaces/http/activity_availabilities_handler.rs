use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use uuid::Uuid;

use crate::{
    domain::{activity::repository_error::RepositoryError, auth::AuthUser},
    interfaces::http::{
        activity_availabilities_dto::{
            ActivityAvailabilityDto, ActivityAvailabilityListParams, ActivityAvailabilityStatusDto,
            CreateActivityAvailabilityDto,
        },
        extractors::{ApiJson, ApiPath, ApiQuery},
        http_error::error_response,
        router::AppState,
    },
    presentation::middleware::auth::AuthExtractor,
};

pub async fn list_activity_availabilities(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiQuery(params): ApiQuery<ActivityAvailabilityListParams>,
) -> Result<Json<Vec<ActivityAvailabilityDto>>, ActivityAvailabilitiesHttpError> {
    authorize_admin(&state, &user)?;
    let query = params
        .into_query()
        .map_err(ActivityAvailabilitiesHttpError::BadRequest)?;
    Ok(Json(
        state
            .service
            .list_activity_availabilities(&query)
            .await?
            .into_iter()
            .map(Into::into)
            .collect(),
    ))
}

pub async fn get_activity_availability(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<ActivityAvailabilityDto>, ActivityAvailabilitiesHttpError> {
    authorize_admin(&state, &user)?;
    Ok(Json(
        state
            .service
            .find_activity_availability(id)
            .await?
            .ok_or(ActivityAvailabilitiesHttpError::NotFound)?
            .into(),
    ))
}

pub async fn create_activity_availability(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiJson(payload): ApiJson<CreateActivityAvailabilityDto>,
) -> Result<(StatusCode, Json<ActivityAvailabilityDto>), ActivityAvailabilitiesHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload.into();
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .service
                .create_activity_availability(&command)
                .await?
                .into(),
        ),
    ))
}

pub async fn set_activity_availability_status(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<ActivityAvailabilityStatusDto>,
) -> Result<Json<ActivityAvailabilityDto>, ActivityAvailabilitiesHttpError> {
    authorize_admin(&state, &user)?;
    Ok(Json(
        state
            .service
            .set_activity_availability_active(id, payload.active)
            .await?
            .into(),
    ))
}

pub async fn delete_activity_availability(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, ActivityAvailabilitiesHttpError> {
    authorize_admin(&state, &user)?;
    state.service.delete_activity_availability(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn authorize_admin(
    state: &AppState,
    user: &AuthUser,
) -> Result<(), ActivityAvailabilitiesHttpError> {
    if user.has_permission(&state.admin_permission_id) {
        Ok(())
    } else {
        Err(ActivityAvailabilitiesHttpError::Forbidden)
    }
}

pub enum ActivityAvailabilitiesHttpError {
    BadRequest(String),
    Forbidden,
    NotFound,
    Conflict(String),
    Repository,
}

impl From<RepositoryError> for ActivityAvailabilitiesHttpError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound,
            RepositoryError::DuplicateKey => Self::Conflict(
                "The activity is already configured for this period and group.".to_string(),
            ),
            RepositoryError::InactiveReference => Self::Conflict(
                "The activity, classification, period, group and course must be active."
                    .to_string(),
            ),
            error => {
                tracing::error!("Activity availability operation failed: {error}");
                Self::Repository
            }
        }
    }
}

impl IntoResponse for ActivityAvailabilitiesHttpError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::BadRequest(value) => (StatusCode::BAD_REQUEST, value),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Forbidden.".to_string()),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "Activity availability or related resource not found.".to_string(),
            ),
            Self::Conflict(value) => (StatusCode::CONFLICT, value),
            Self::Repository => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error.".to_string(),
            ),
        };
        error_response(status, &message)
    }
}
