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
        academic_periods_dto::{
            AcademicPeriodDto, AcademicPeriodListParams, AcademicPeriodStatusDto,
            CreateAcademicPeriodDto, UpdateAcademicPeriodDto,
        },
        extractors::{ApiJson, ApiPath, ApiQuery},
        http_error::error_response,
        router::AppState,
    },
    presentation::middleware::auth::AuthExtractor,
};

pub async fn list_academic_periods(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiQuery(params): ApiQuery<AcademicPeriodListParams>,
) -> Result<Json<Vec<AcademicPeriodDto>>, AcademicPeriodsHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let query = params
        .into_query(!is_admin)
        .map_err(AcademicPeriodsHttpError::BadRequest)?;
    let periods = state.service.list_academic_periods(&query).await?;

    Ok(Json(
        periods.into_iter().map(AcademicPeriodDto::from).collect(),
    ))
}

pub async fn get_academic_period(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<AcademicPeriodDto>, AcademicPeriodsHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let period = state
        .service
        .find_academic_period(id)
        .await?
        .ok_or(AcademicPeriodsHttpError::NotFound)?;

    if !is_admin && !period.active {
        return Err(AcademicPeriodsHttpError::NotFound);
    }

    Ok(Json(period.into()))
}

pub async fn create_academic_period(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiJson(payload): ApiJson<CreateAcademicPeriodDto>,
) -> Result<(StatusCode, Json<AcademicPeriodDto>), AcademicPeriodsHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(AcademicPeriodsHttpError::BadRequest)?;
    let period = state.service.create_academic_period(&command).await?;

    Ok((StatusCode::CREATED, Json(period.into())))
}

pub async fn update_academic_period(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<UpdateAcademicPeriodDto>,
) -> Result<Json<AcademicPeriodDto>, AcademicPeriodsHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(AcademicPeriodsHttpError::BadRequest)?;
    let period = state.service.update_academic_period(id, &command).await?;

    Ok(Json(period.into()))
}

pub async fn set_academic_period_status(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<AcademicPeriodStatusDto>,
) -> Result<Json<AcademicPeriodDto>, AcademicPeriodsHttpError> {
    authorize_admin(&state, &user)?;
    let period = state
        .service
        .set_academic_period_active(id, payload.active)
        .await?;

    Ok(Json(period.into()))
}

pub async fn delete_academic_period(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, AcademicPeriodsHttpError> {
    authorize_admin(&state, &user)?;
    state.service.delete_academic_period(id).await?;

    Ok(StatusCode::NO_CONTENT)
}

fn authorize_reader(state: &AppState, user: &AuthUser) -> Result<bool, AcademicPeriodsHttpError> {
    let is_admin = user.has_permission(&state.admin_permission_id);
    if is_admin || user.has_permission(&state.teacher_permission_id) {
        Ok(is_admin)
    } else {
        Err(AcademicPeriodsHttpError::Forbidden)
    }
}

fn authorize_admin(state: &AppState, user: &AuthUser) -> Result<(), AcademicPeriodsHttpError> {
    if user.has_permission(&state.admin_permission_id) {
        Ok(())
    } else {
        Err(AcademicPeriodsHttpError::Forbidden)
    }
}

pub enum AcademicPeriodsHttpError {
    BadRequest(String),
    Forbidden,
    NotFound,
    Conflict(String),
    Repository,
}

impl From<RepositoryError> for AcademicPeriodsHttpError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound,
            RepositoryError::DuplicateKey => {
                Self::Conflict("An academic period with this code already exists.".to_string())
            }
            RepositoryError::EntityInUse => Self::Conflict(
                "The academic period is referenced by teaching contexts.".to_string(),
            ),
            RepositoryError::InactiveReference => Self::Conflict(
                "The academic period type must be active for this operation.".to_string(),
            ),
            error => {
                tracing::error!("Academic period operation failed: {error}");
                Self::Repository
            }
        }
    }
}

impl IntoResponse for AcademicPeriodsHttpError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::BadRequest(error) => (StatusCode::BAD_REQUEST, error),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Forbidden.".to_string()),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "Academic period or period type not found.".to_string(),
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
