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
        extractors::{ApiJson, ApiPath, ApiQuery},
        http_error::error_response,
        router::AppState,
        teaching_contexts_dto::{
            CreateTeachingContextDto, CurrentTeachingContextDto, CurrentTeachingContextsDto,
            TeachingContextDto, TeachingContextListParams, TeachingContextStatusDto,
        },
    },
    presentation::middleware::auth::AuthExtractor,
};

pub async fn list_teaching_contexts(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiQuery(params): ApiQuery<TeachingContextListParams>,
) -> Result<Json<Vec<TeachingContextDto>>, TeachingContextsHttpError> {
    authorize_admin(&state, &user)?;
    let query = params
        .into_query()
        .map_err(TeachingContextsHttpError::BadRequest)?;
    Ok(Json(
        state
            .service
            .list_teaching_contexts(&query)
            .await?
            .into_iter()
            .map(TeachingContextDto::from)
            .collect(),
    ))
}

pub async fn list_my_teaching_contexts(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
) -> Result<Json<CurrentTeachingContextsDto>, TeachingContextsHttpError> {
    authorize_teacher_or_admin(&state, &user)?;
    let contexts = state
        .service
        .list_current_teaching_contexts(user.user_id)
        .await?
        .into_iter()
        .map(CurrentTeachingContextDto::from)
        .collect();
    Ok(Json(CurrentTeachingContextsDto { contexts }))
}

pub async fn get_teaching_context(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<TeachingContextDto>, TeachingContextsHttpError> {
    authorize_admin(&state, &user)?;
    let context = state
        .service
        .find_teaching_context(id)
        .await?
        .ok_or(TeachingContextsHttpError::NotFound)?;
    Ok(Json(context.into()))
}

pub async fn create_teaching_context(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiJson(payload): ApiJson<CreateTeachingContextDto>,
) -> Result<(StatusCode, Json<TeachingContextDto>), TeachingContextsHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload.into();
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .service
                .create_teaching_context(&command)
                .await?
                .into(),
        ),
    ))
}

pub async fn set_teaching_context_status(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<TeachingContextStatusDto>,
) -> Result<Json<TeachingContextDto>, TeachingContextsHttpError> {
    authorize_admin(&state, &user)?;
    Ok(Json(
        state
            .service
            .set_teaching_context_active(id, payload.active)
            .await?
            .into(),
    ))
}

pub async fn delete_teaching_context(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, TeachingContextsHttpError> {
    authorize_admin(&state, &user)?;
    state.service.delete_teaching_context(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn authorize_admin(state: &AppState, user: &AuthUser) -> Result<(), TeachingContextsHttpError> {
    if user.has_permission(&state.admin_permission_id) {
        Ok(())
    } else {
        Err(TeachingContextsHttpError::Forbidden)
    }
}

fn authorize_teacher_or_admin(
    state: &AppState,
    user: &AuthUser,
) -> Result<(), TeachingContextsHttpError> {
    if user.has_permission(&state.teacher_permission_id)
        || user.has_permission(&state.admin_permission_id)
    {
        Ok(())
    } else {
        Err(TeachingContextsHttpError::Forbidden)
    }
}

pub enum TeachingContextsHttpError {
    BadRequest(String),
    Forbidden,
    NotFound,
    Conflict(String),
    Repository,
}

impl From<RepositoryError> for TeachingContextsHttpError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound,
            RepositoryError::DuplicateKey => Self::Conflict(
                "This teacher already has the period and group assignment.".to_string(),
            ),
            RepositoryError::EntityInUse => Self::Conflict(
                "The teaching context is referenced by activity sessions.".to_string(),
            ),
            RepositoryError::InactiveReference => Self::Conflict(
                "The academic period, group and course must be active for this operation."
                    .to_string(),
            ),
            error => {
                tracing::error!("Teaching context operation failed: {error}");
                Self::Repository
            }
        }
    }
}

impl IntoResponse for TeachingContextsHttpError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::BadRequest(error) => (StatusCode::BAD_REQUEST, error),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Forbidden.".to_string()),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "Teaching context, academic period or group not found.".to_string(),
            ),
            Self::Conflict(error) => (StatusCode::CONFLICT, error),
            Self::Repository => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error.".to_string(),
            ),
        };
        error_response(status, &error)
    }
}
