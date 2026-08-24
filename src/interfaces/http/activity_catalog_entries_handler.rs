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
        activity_catalog_entries_dto::{
            ActivityCatalogEntryDto, ActivityCatalogEntryListParams, ActivityCatalogEntryStatusDto,
            CreateActivityCatalogEntryDto,
        },
        extractors::{ApiJson, ApiPath, ApiQuery},
        http_error::error_response,
        router::AppState,
    },
    presentation::middleware::auth::AuthExtractor,
};

pub async fn list_activity_catalog_entries(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiQuery(params): ApiQuery<ActivityCatalogEntryListParams>,
) -> Result<Json<Vec<ActivityCatalogEntryDto>>, ActivityCatalogEntriesHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let query = params
        .into_query(!is_admin)
        .map_err(ActivityCatalogEntriesHttpError::BadRequest)?;
    Ok(Json(
        state
            .service
            .list_activity_catalog_entries(&query)
            .await?
            .into_iter()
            .map(Into::into)
            .collect(),
    ))
}

pub async fn get_activity_catalog_entry(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<ActivityCatalogEntryDto>, ActivityCatalogEntriesHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    Ok(Json(
        state
            .service
            .find_activity_catalog_entry(id, !is_admin)
            .await?
            .ok_or(ActivityCatalogEntriesHttpError::NotFound)?
            .into(),
    ))
}

pub async fn create_activity_catalog_entry(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiJson(payload): ApiJson<CreateActivityCatalogEntryDto>,
) -> Result<(StatusCode, Json<ActivityCatalogEntryDto>), ActivityCatalogEntriesHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload.into();
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .service
                .create_activity_catalog_entry(&command)
                .await?
                .into(),
        ),
    ))
}

pub async fn set_activity_catalog_entry_status(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<ActivityCatalogEntryStatusDto>,
) -> Result<Json<ActivityCatalogEntryDto>, ActivityCatalogEntriesHttpError> {
    authorize_admin(&state, &user)?;
    Ok(Json(
        state
            .service
            .set_activity_catalog_entry_active(id, payload.active)
            .await?
            .into(),
    ))
}

pub async fn delete_activity_catalog_entry(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, ActivityCatalogEntriesHttpError> {
    authorize_admin(&state, &user)?;
    state.service.delete_activity_catalog_entry(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn authorize_reader(
    state: &AppState,
    user: &AuthUser,
) -> Result<bool, ActivityCatalogEntriesHttpError> {
    let is_admin = user.has_permission(&state.admin_permission_id);
    if is_admin || user.has_permission(&state.teacher_permission_id) {
        Ok(is_admin)
    } else {
        Err(ActivityCatalogEntriesHttpError::Forbidden)
    }
}
fn authorize_admin(
    state: &AppState,
    user: &AuthUser,
) -> Result<(), ActivityCatalogEntriesHttpError> {
    if user.has_permission(&state.admin_permission_id) {
        Ok(())
    } else {
        Err(ActivityCatalogEntriesHttpError::Forbidden)
    }
}

pub enum ActivityCatalogEntriesHttpError {
    BadRequest(String),
    Forbidden,
    NotFound,
    Conflict(String),
    Repository,
}
impl From<RepositoryError> for ActivityCatalogEntriesHttpError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound,
            RepositoryError::DuplicateKey => {
                Self::Conflict("The activity already has a catalog classification.".to_string())
            }
            RepositoryError::InactiveReference => {
                Self::Conflict("The activity, model and category must be active.".to_string())
            }
            error => {
                tracing::error!("Activity catalog entry operation failed: {error}");
                Self::Repository
            }
        }
    }
}
impl IntoResponse for ActivityCatalogEntriesHttpError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::BadRequest(value) => (StatusCode::BAD_REQUEST, value),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Forbidden.".to_string()),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "Activity catalog entry or related resource not found.".to_string(),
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
