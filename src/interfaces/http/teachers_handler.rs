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
        extractors::{ApiJson, ApiPath},
        http_error::error_response,
        router::AppState,
        teachers_dto::{TeacherDto, UpsertTeacherDto},
    },
    presentation::middleware::auth::AuthExtractor,
};

pub async fn list_teachers(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
) -> Result<Json<Vec<TeacherDto>>, TeachersHttpError> {
    authorize_admin(&state, &user)?;
    let teachers = state
        .service
        .list_teachers()
        .await?
        .into_iter()
        .map(TeacherDto::from)
        .collect();
    Ok(Json(teachers))
}

pub async fn upsert_teacher(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(teacher_id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<UpsertTeacherDto>,
) -> Result<Json<TeacherDto>, TeachersHttpError> {
    authorize_admin(&state, &user)?;
    let email = payload
        .normalized_email()
        .map_err(TeachersHttpError::BadRequest)?;
    let teacher = state.service.upsert_teacher(teacher_id, &email).await?;
    Ok(Json(teacher.into()))
}

fn authorize_admin(state: &AppState, user: &AuthUser) -> Result<(), TeachersHttpError> {
    if user.has_permission(&state.admin_permission_id) {
        Ok(())
    } else {
        Err(TeachersHttpError::Forbidden)
    }
}

pub enum TeachersHttpError {
    BadRequest(String),
    Forbidden,
    Conflict,
    Repository,
}

impl From<RepositoryError> for TeachersHttpError {
    fn from(error: RepositoryError) -> Self {
        if matches!(error, RepositoryError::DuplicateKey) {
            return Self::Conflict;
        }
        tracing::error!("Teacher persistence failed: {error}");
        Self::Repository
    }
}

impl IntoResponse for TeachersHttpError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Forbidden.".to_string()),
            Self::Conflict => (
                StatusCode::CONFLICT,
                "Teacher email already exists.".to_string(),
            ),
            Self::Repository => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error.".to_string(),
            ),
        };
        error_response(status, message)
    }
}
