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
        activity_suggestions_dto::{
            ActivitySuggestionDto, ActivitySuggestionListParams, CreateActivitySuggestionDto,
            ReviewActivitySuggestionDto, UpdateActivitySuggestionDto,
        },
        extractors::{ApiJson, ApiPath, ApiQuery},
        http_error::error_response,
        router::AppState,
    },
    presentation::middleware::auth::AuthExtractor,
};

pub async fn create_activity_suggestion(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiJson(payload): ApiJson<CreateActivitySuggestionDto>,
) -> Result<(StatusCode, Json<ActivitySuggestionDto>), ActivitySuggestionsHttpError> {
    authorize_teacher(&state, &user)?;
    let command = payload
        .into_command(user.user_id)
        .map_err(ActivitySuggestionsHttpError::BadRequest)?;
    let suggestion = state.service.create_activity_suggestion(&command).await?;
    Ok((StatusCode::CREATED, Json(suggestion.into())))
}

pub async fn list_activity_suggestions(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiQuery(params): ApiQuery<ActivitySuggestionListParams>,
) -> Result<Json<Vec<ActivitySuggestionDto>>, ActivitySuggestionsHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let query = params
        .into_query((!is_admin).then_some(user.user_id))
        .map_err(ActivitySuggestionsHttpError::BadRequest)?;
    let suggestions = state.service.list_activity_suggestions(&query).await?;
    Ok(Json(
        suggestions
            .into_iter()
            .map(ActivitySuggestionDto::from)
            .collect(),
    ))
}

pub async fn get_activity_suggestion(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<ActivitySuggestionDto>, ActivitySuggestionsHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let suggestion = find_visible(&state, &user, id, is_admin).await?;
    Ok(Json(suggestion.into()))
}

pub async fn update_activity_suggestion(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<UpdateActivitySuggestionDto>,
) -> Result<Json<ActivitySuggestionDto>, ActivitySuggestionsHttpError> {
    authorize_teacher(&state, &user)?;
    find_visible(&state, &user, id, false).await?;
    let command = payload
        .into_command()
        .map_err(ActivitySuggestionsHttpError::BadRequest)?;
    let suggestion = state
        .service
        .update_activity_suggestion(id, user.user_id, &command)
        .await?;
    Ok(Json(suggestion.into()))
}

pub async fn remove_activity_suggestion(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, ActivitySuggestionsHttpError> {
    authorize_teacher(&state, &user)?;
    find_visible(&state, &user, id, false).await?;
    state
        .service
        .remove_activity_suggestion(id, user.user_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn review_activity_suggestion(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<ReviewActivitySuggestionDto>,
) -> Result<Json<ActivitySuggestionDto>, ActivitySuggestionsHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(ActivitySuggestionsHttpError::BadRequest)?;
    let suggestion = state
        .service
        .review_activity_suggestion(id, user.user_id, &command)
        .await?;
    Ok(Json(suggestion.into()))
}

async fn find_visible(
    state: &AppState,
    user: &AuthUser,
    id: Uuid,
    is_admin: bool,
) -> Result<crate::domain::activity_suggestion::ActivitySuggestion, ActivitySuggestionsHttpError> {
    let suggestion = state
        .service
        .find_activity_suggestion(id)
        .await?
        .ok_or(ActivitySuggestionsHttpError::NotFound)?;
    if !is_admin && suggestion.teacher_id != user.user_id {
        return Err(ActivitySuggestionsHttpError::Forbidden);
    }
    Ok(suggestion)
}

fn authorize_reader(
    state: &AppState,
    user: &AuthUser,
) -> Result<bool, ActivitySuggestionsHttpError> {
    let is_admin = user.has_permission(&state.admin_permission_id);
    if is_admin || user.has_permission(&state.teacher_permission_id) {
        Ok(is_admin)
    } else {
        Err(ActivitySuggestionsHttpError::Forbidden)
    }
}

fn authorize_teacher(
    state: &AppState,
    user: &AuthUser,
) -> Result<(), ActivitySuggestionsHttpError> {
    if user.has_permission(&state.teacher_permission_id) {
        Ok(())
    } else {
        Err(ActivitySuggestionsHttpError::Forbidden)
    }
}

fn authorize_admin(state: &AppState, user: &AuthUser) -> Result<(), ActivitySuggestionsHttpError> {
    if user.has_permission(&state.admin_permission_id) {
        Ok(())
    } else {
        Err(ActivitySuggestionsHttpError::Forbidden)
    }
}

pub enum ActivitySuggestionsHttpError {
    BadRequest(String),
    Forbidden,
    NotFound,
    Conflict(String),
    Repository,
}

impl From<RepositoryError> for ActivitySuggestionsHttpError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound,
            RepositoryError::DuplicateKey => {
                Self::Conflict("An activity definition with this code already exists.".to_string())
            }
            RepositoryError::EntityInUse => Self::Conflict(
                "The approved activity definition has associated segments.".to_string(),
            ),
            RepositoryError::ConcurrencyConflict => Self::Conflict(
                "The activity suggestion is no longer in a valid state for this operation."
                    .to_string(),
            ),
            RepositoryError::InactiveReference => Self::Conflict(
                "The category, model and teaching context relations must be active and the period must be current."
                    .to_string(),
            ),
            error => {
                tracing::error!("Activity suggestion operation failed: {error}");
                Self::Repository
            }
        }
    }
}

impl IntoResponse for ActivitySuggestionsHttpError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::BadRequest(error) => (StatusCode::BAD_REQUEST, error),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Forbidden.".to_string()),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "Activity suggestion not found.".to_string(),
            ),
            Self::Conflict(error) => (StatusCode::CONFLICT, error),
            Self::Repository => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error.".to_string(),
            ),
        };
        error_response(status, error)
    }
}
