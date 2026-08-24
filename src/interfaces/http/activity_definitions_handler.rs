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
        activity_definitions_dto::{
            ActivityDefinitionDto, ActivityDefinitionListParams, ActivityDefinitionStatusDto,
            ContextualActivityDefinitionListDto, CreateActivityDefinitionDto,
            UpdateActivityDefinitionDto,
        },
        extractors::{ApiJson, ApiPath, ApiQuery},
        http_error::error_response,
        router::AppState,
    },
    presentation::middleware::auth::AuthExtractor,
};

pub async fn list_activity_definitions(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiQuery(params): ApiQuery<ActivityDefinitionListParams>,
) -> Result<Response, ActivityDefinitionsHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    if let Some(context_id) = params.teaching_context_id {
        let context = state
            .service
            .find_teaching_context(context_id)
            .await?
            .ok_or(ActivityDefinitionsHttpError::NotFound)?;
        if !context.active {
            return Err(ActivityDefinitionsHttpError::NotFound);
        }
        if !is_admin && context.teacher_id != user.user_id {
            return Err(ActivityDefinitionsHttpError::Forbidden);
        }
        let query = params
            .into_contextual_query(context_id)
            .map_err(ActivityDefinitionsHttpError::BadRequest)?;
        let limit = query.limit;
        let offset = query.offset;
        let items = state
            .service
            .list_contextual_activity_definitions(&query)
            .await?
            .into_iter()
            .map(Into::into)
            .collect();
        return Ok(Json(ContextualActivityDefinitionListDto {
            items,
            limit,
            offset,
        })
        .into_response());
    }
    let query = params
        .into_query(!is_admin)
        .map_err(ActivityDefinitionsHttpError::BadRequest)?;
    let definitions = state.service.list_activity_definitions(&query).await?;

    Ok(Json(
        definitions
            .into_iter()
            .map(ActivityDefinitionDto::from)
            .collect::<Vec<_>>(),
    )
    .into_response())
}

pub async fn get_activity_definition(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<ActivityDefinitionDto>, ActivityDefinitionsHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let definition = state
        .service
        .find_activity_definition(id)
        .await?
        .ok_or(ActivityDefinitionsHttpError::NotFound)?;

    if !is_admin && !definition.active {
        return Err(ActivityDefinitionsHttpError::NotFound);
    }

    Ok(Json(definition.into()))
}

pub async fn create_activity_definition(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiJson(payload): ApiJson<CreateActivityDefinitionDto>,
) -> Result<(StatusCode, Json<ActivityDefinitionDto>), ActivityDefinitionsHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(ActivityDefinitionsHttpError::BadRequest)?;
    let definition = state.service.create_activity_definition(&command).await?;

    Ok((StatusCode::CREATED, Json(definition.into())))
}

pub async fn update_activity_definition(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<UpdateActivityDefinitionDto>,
) -> Result<Json<ActivityDefinitionDto>, ActivityDefinitionsHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(ActivityDefinitionsHttpError::BadRequest)?;
    let definition = state
        .service
        .update_activity_definition(id, &command)
        .await?;

    Ok(Json(definition.into()))
}

pub async fn set_activity_definition_status(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<ActivityDefinitionStatusDto>,
) -> Result<Json<ActivityDefinitionDto>, ActivityDefinitionsHttpError> {
    authorize_admin(&state, &user)?;
    let definition = state
        .service
        .set_activity_definition_active(id, payload.active)
        .await?;

    Ok(Json(definition.into()))
}

pub async fn delete_activity_definition(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, ActivityDefinitionsHttpError> {
    authorize_admin(&state, &user)?;
    state.service.delete_activity_definition(id).await?;

    Ok(StatusCode::NO_CONTENT)
}

fn authorize_reader(
    state: &AppState,
    user: &AuthUser,
) -> Result<bool, ActivityDefinitionsHttpError> {
    let is_admin = user.has_permission(&state.admin_permission_id);
    if is_admin || user.has_permission(&state.teacher_permission_id) {
        Ok(is_admin)
    } else {
        Err(ActivityDefinitionsHttpError::Forbidden)
    }
}

fn authorize_admin(state: &AppState, user: &AuthUser) -> Result<(), ActivityDefinitionsHttpError> {
    if user.has_permission(&state.admin_permission_id) {
        Ok(())
    } else {
        Err(ActivityDefinitionsHttpError::Forbidden)
    }
}

pub enum ActivityDefinitionsHttpError {
    BadRequest(String),
    Forbidden,
    NotFound,
    Conflict(String),
    Repository,
}

impl From<RepositoryError> for ActivityDefinitionsHttpError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound,
            RepositoryError::DuplicateKey => {
                Self::Conflict("An activity definition with this code already exists.".to_string())
            }
            RepositoryError::EntityInUse => Self::Conflict(
                "The activity definition is referenced by historical records.".to_string(),
            ),
            RepositoryError::InactiveReference => Self::Conflict(
                "The activity category and pedagogical model must be active.".to_string(),
            ),
            error => {
                tracing::error!("Activity definition operation failed: {error}");
                Self::Repository
            }
        }
    }
}

impl IntoResponse for ActivityDefinitionsHttpError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::BadRequest(error) => (StatusCode::BAD_REQUEST, error),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Forbidden.".to_string()),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "Activity definition not found.".to_string(),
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
