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
        academic_period_types_dto::{
            AcademicPeriodTypeDto, AcademicPeriodTypeListParams, AcademicPeriodTypeStatusDto,
            CreateAcademicPeriodTypeDto, UpdateAcademicPeriodTypeDto,
        },
        extractors::{ApiJson, ApiPath, ApiQuery},
        http_error::error_response,
        router::AppState,
    },
    presentation::middleware::auth::AuthExtractor,
};

pub async fn list_academic_period_types(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiQuery(params): ApiQuery<AcademicPeriodTypeListParams>,
) -> Result<Json<Vec<AcademicPeriodTypeDto>>, AcademicPeriodTypesHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let query = params
        .into_query(!is_admin)
        .map_err(AcademicPeriodTypesHttpError::BadRequest)?;
    let period_types = state.service.list_academic_period_types(&query).await?;

    Ok(Json(
        period_types
            .into_iter()
            .map(AcademicPeriodTypeDto::from)
            .collect(),
    ))
}

pub async fn get_academic_period_type(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<AcademicPeriodTypeDto>, AcademicPeriodTypesHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let period_type = state
        .service
        .find_academic_period_type(id)
        .await?
        .ok_or(AcademicPeriodTypesHttpError::NotFound)?;

    if !is_admin && !period_type.active {
        return Err(AcademicPeriodTypesHttpError::NotFound);
    }

    Ok(Json(period_type.into()))
}

pub async fn create_academic_period_type(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiJson(payload): ApiJson<CreateAcademicPeriodTypeDto>,
) -> Result<(StatusCode, Json<AcademicPeriodTypeDto>), AcademicPeriodTypesHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(AcademicPeriodTypesHttpError::BadRequest)?;
    let period_type = state.service.create_academic_period_type(&command).await?;

    Ok((StatusCode::CREATED, Json(period_type.into())))
}

pub async fn update_academic_period_type(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<UpdateAcademicPeriodTypeDto>,
) -> Result<Json<AcademicPeriodTypeDto>, AcademicPeriodTypesHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(AcademicPeriodTypesHttpError::BadRequest)?;
    let period_type = state
        .service
        .update_academic_period_type(id, &command)
        .await?;

    Ok(Json(period_type.into()))
}

pub async fn set_academic_period_type_status(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<AcademicPeriodTypeStatusDto>,
) -> Result<Json<AcademicPeriodTypeDto>, AcademicPeriodTypesHttpError> {
    authorize_admin(&state, &user)?;
    let period_type = state
        .service
        .set_academic_period_type_active(id, payload.active)
        .await?;

    Ok(Json(period_type.into()))
}

pub async fn delete_academic_period_type(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, AcademicPeriodTypesHttpError> {
    authorize_admin(&state, &user)?;
    state.service.delete_academic_period_type(id).await?;

    Ok(StatusCode::NO_CONTENT)
}

fn authorize_reader(
    state: &AppState,
    user: &AuthUser,
) -> Result<bool, AcademicPeriodTypesHttpError> {
    let is_admin = user.has_permission(&state.admin_permission_id);
    if is_admin || user.has_permission(&state.teacher_permission_id) {
        Ok(is_admin)
    } else {
        Err(AcademicPeriodTypesHttpError::Forbidden)
    }
}

fn authorize_admin(state: &AppState, user: &AuthUser) -> Result<(), AcademicPeriodTypesHttpError> {
    if user.has_permission(&state.admin_permission_id) {
        Ok(())
    } else {
        Err(AcademicPeriodTypesHttpError::Forbidden)
    }
}

pub enum AcademicPeriodTypesHttpError {
    BadRequest(String),
    Forbidden,
    NotFound,
    Conflict(String),
    Repository,
}

impl From<RepositoryError> for AcademicPeriodTypesHttpError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound,
            RepositoryError::DuplicateKey => Self::Conflict(
                "An academic period type with this code or name already exists.".to_string(),
            ),
            RepositoryError::EntityInUse => Self::Conflict(
                "The academic period type is referenced by academic periods.".to_string(),
            ),
            error => {
                tracing::error!("Academic period type operation failed: {error}");
                Self::Repository
            }
        }
    }
}

impl IntoResponse for AcademicPeriodTypesHttpError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::BadRequest(error) => (StatusCode::BAD_REQUEST, error),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Forbidden.".to_string()),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "Academic period type not found.".to_string(),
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
