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
        activity_categories_dto::{
            ActivityCategoryDto, ActivityCategoryListParams, ActivityCategoryStatusDto,
            CreateActivityCategoryDto, UpdateActivityCategoryDto,
        },
        extractors::{ApiJson, ApiPath, ApiQuery},
        http_error::error_response,
        router::AppState,
    },
    presentation::middleware::auth::AuthExtractor,
};

pub async fn list_activity_categories(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiQuery(params): ApiQuery<ActivityCategoryListParams>,
) -> Result<Json<Vec<ActivityCategoryDto>>, ActivityCategoriesHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let query = params
        .into_query(!is_admin)
        .map_err(ActivityCategoriesHttpError::BadRequest)?;
    Ok(Json(
        state
            .service
            .list_activity_categories(&query)
            .await?
            .into_iter()
            .map(ActivityCategoryDto::from)
            .collect(),
    ))
}

pub async fn get_activity_category(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<ActivityCategoryDto>, ActivityCategoriesHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let category = state
        .service
        .find_activity_category(id, !is_admin)
        .await?
        .ok_or(ActivityCategoriesHttpError::NotFound)?;
    Ok(Json(category.into()))
}

pub async fn create_activity_category(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiJson(payload): ApiJson<CreateActivityCategoryDto>,
) -> Result<(StatusCode, Json<ActivityCategoryDto>), ActivityCategoriesHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(ActivityCategoriesHttpError::BadRequest)?;
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .service
                .create_activity_category(&command)
                .await?
                .into(),
        ),
    ))
}

pub async fn update_activity_category(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<UpdateActivityCategoryDto>,
) -> Result<Json<ActivityCategoryDto>, ActivityCategoriesHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(ActivityCategoriesHttpError::BadRequest)?;
    Ok(Json(
        state
            .service
            .update_activity_category(id, &command)
            .await?
            .into(),
    ))
}

pub async fn set_activity_category_status(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<ActivityCategoryStatusDto>,
) -> Result<Json<ActivityCategoryDto>, ActivityCategoriesHttpError> {
    authorize_admin(&state, &user)?;
    Ok(Json(
        state
            .service
            .set_activity_category_active(id, payload.active)
            .await?
            .into(),
    ))
}

pub async fn delete_activity_category(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, ActivityCategoriesHttpError> {
    authorize_admin(&state, &user)?;
    state.service.delete_activity_category(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn authorize_reader(
    state: &AppState,
    user: &AuthUser,
) -> Result<bool, ActivityCategoriesHttpError> {
    let is_admin = user.has_permission(&state.admin_permission_id);
    if is_admin || user.has_permission(&state.teacher_permission_id) {
        Ok(is_admin)
    } else {
        Err(ActivityCategoriesHttpError::Forbidden)
    }
}

fn authorize_admin(state: &AppState, user: &AuthUser) -> Result<(), ActivityCategoriesHttpError> {
    if user.has_permission(&state.admin_permission_id) {
        Ok(())
    } else {
        Err(ActivityCategoriesHttpError::Forbidden)
    }
}

pub enum ActivityCategoriesHttpError {
    BadRequest(String),
    Forbidden,
    NotFound,
    Conflict(String),
    Repository,
}

impl From<RepositoryError> for ActivityCategoriesHttpError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound,
            RepositoryError::DuplicateKey => Self::Conflict(
                "A category with this code or sort_order already exists in the model.".to_string(),
            ),
            RepositoryError::EntityInUse => {
                Self::Conflict("The category is referenced by catalog entries.".to_string())
            }
            RepositoryError::InactiveReference => {
                Self::Conflict("The pedagogical model must be active.".to_string())
            }
            RepositoryError::MappingError(error) => Self::BadRequest(error),
            error => {
                tracing::error!("Activity category operation failed: {error}");
                Self::Repository
            }
        }
    }
}

impl IntoResponse for ActivityCategoriesHttpError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::BadRequest(error) => (StatusCode::BAD_REQUEST, error),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Forbidden.".to_string()),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "Activity category or pedagogical model not found.".to_string(),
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
