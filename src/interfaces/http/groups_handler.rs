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
        groups_dto::{CreateGroupDto, GroupDto, GroupListParams, GroupStatusDto, UpdateGroupDto},
        http_error::error_response,
        router::AppState,
    },
    presentation::middleware::auth::AuthExtractor,
};

pub async fn list_groups(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiQuery(params): ApiQuery<GroupListParams>,
) -> Result<Json<Vec<GroupDto>>, GroupsHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let query = params
        .into_query(!is_admin)
        .map_err(GroupsHttpError::BadRequest)?;
    Ok(Json(
        state
            .service
            .list_groups(&query)
            .await?
            .into_iter()
            .map(GroupDto::from)
            .collect(),
    ))
}

pub async fn get_group(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<GroupDto>, GroupsHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let group = state
        .service
        .find_group(id)
        .await?
        .ok_or(GroupsHttpError::NotFound)?;
    if !is_admin && !group.active {
        return Err(GroupsHttpError::NotFound);
    }
    Ok(Json(group.into()))
}

pub async fn create_group(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiJson(payload): ApiJson<CreateGroupDto>,
) -> Result<(StatusCode, Json<GroupDto>), GroupsHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(GroupsHttpError::BadRequest)?;
    Ok((
        StatusCode::CREATED,
        Json(state.service.create_group(&command).await?.into()),
    ))
}

pub async fn update_group(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<UpdateGroupDto>,
) -> Result<Json<GroupDto>, GroupsHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(GroupsHttpError::BadRequest)?;
    Ok(Json(state.service.update_group(id, &command).await?.into()))
}

pub async fn set_group_status(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<GroupStatusDto>,
) -> Result<Json<GroupDto>, GroupsHttpError> {
    authorize_admin(&state, &user)?;
    Ok(Json(
        state
            .service
            .set_group_active(id, payload.active)
            .await?
            .into(),
    ))
}

pub async fn delete_group(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, GroupsHttpError> {
    authorize_admin(&state, &user)?;
    state.service.delete_group(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn authorize_reader(state: &AppState, user: &AuthUser) -> Result<bool, GroupsHttpError> {
    let is_admin = user.has_permission(&state.admin_permission_id);
    if is_admin || user.has_permission(&state.teacher_permission_id) {
        Ok(is_admin)
    } else {
        Err(GroupsHttpError::Forbidden)
    }
}

fn authorize_admin(state: &AppState, user: &AuthUser) -> Result<(), GroupsHttpError> {
    if user.has_permission(&state.admin_permission_id) {
        Ok(())
    } else {
        Err(GroupsHttpError::Forbidden)
    }
}

pub enum GroupsHttpError {
    BadRequest(String),
    Forbidden,
    NotFound,
    Conflict(String),
    Repository,
}

impl From<RepositoryError> for GroupsHttpError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound,
            RepositoryError::DuplicateKey => {
                Self::Conflict("A group with this code already exists in the course.".to_string())
            }
            RepositoryError::EntityInUse => {
                Self::Conflict("The group is referenced by teaching contexts.".to_string())
            }
            RepositoryError::InactiveReference => {
                Self::Conflict("The course must be active for this operation.".to_string())
            }
            error => {
                tracing::error!("Group operation failed: {error}");
                Self::Repository
            }
        }
    }
}

impl IntoResponse for GroupsHttpError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::BadRequest(error) => (StatusCode::BAD_REQUEST, error),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Forbidden.".to_string()),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "Group or course not found.".to_string(),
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
