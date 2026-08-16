use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use uuid::Uuid;

use crate::{
    domain::{activity::repository_error::RepositoryError, auth::AuthUser},
    interfaces::http::{
        activity_sessions_dto::{
            ActivitySessionDetailDto, ActivitySessionHistoryParams, ActivitySessionSummaryDto,
        },
        router::AppState,
    },
    presentation::middleware::auth::AuthExtractor,
};

pub async fn list_activity_sessions(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    Query(params): Query<ActivitySessionHistoryParams>,
) -> Result<Json<Vec<ActivitySessionSummaryDto>>, ActivitySessionsHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let teacher_id = (!is_admin).then_some(user.user_id);
    let query = params
        .into_query(teacher_id)
        .map_err(ActivitySessionsHttpError::BadRequest)?;
    let sessions = state.service.list_activity_sessions(&query).await?;

    Ok(Json(
        sessions
            .into_iter()
            .map(ActivitySessionSummaryDto::from)
            .collect(),
    ))
}

pub async fn get_active_activity_session(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
) -> Result<Json<Option<ActivitySessionSummaryDto>>, ActivitySessionsHttpError> {
    authorize_reader(&state, &user)?;
    let session = state
        .service
        .find_active_activity_session(user.user_id)
        .await?;

    Ok(Json(session.map(ActivitySessionSummaryDto::from)))
}

pub async fn get_activity_session_detail(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    Path(session_id): Path<Uuid>,
) -> Result<Json<ActivitySessionDetailDto>, ActivitySessionsHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let session = state
        .service
        .find_activity_session_detail(session_id)
        .await?
        .ok_or(ActivitySessionsHttpError::NotFound)?;

    if !is_admin && session.teacher_id != user.user_id {
        return Err(ActivitySessionsHttpError::Forbidden);
    }

    Ok(Json(ActivitySessionDetailDto::from(session)))
}

fn authorize_reader(state: &AppState, user: &AuthUser) -> Result<bool, ActivitySessionsHttpError> {
    let is_admin = user.has_permission(&state.admin_permission_id);
    if is_admin || user.has_permission(&state.teacher_permission_id) {
        Ok(is_admin)
    } else {
        Err(ActivitySessionsHttpError::Forbidden)
    }
}

pub enum ActivitySessionsHttpError {
    BadRequest(String),
    Forbidden,
    NotFound,
    Repository,
}

impl From<RepositoryError> for ActivitySessionsHttpError {
    fn from(error: RepositoryError) -> Self {
        tracing::error!("Activity session query failed: {error}");
        Self::Repository
    }
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

impl IntoResponse for ActivitySessionsHttpError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::BadRequest(error) => (StatusCode::BAD_REQUEST, error),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Forbidden.".to_string()),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "Activity session not found.".to_string(),
            ),
            Self::Repository => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error.".to_string(),
            ),
        };

        (status, Json(ErrorResponse { error })).into_response()
    }
}
