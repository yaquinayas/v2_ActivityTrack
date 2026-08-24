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
        pedagogical_models_dto::{
            CreatePedagogicalModelDto, PedagogicalModelDto, PedagogicalModelListParams,
            PedagogicalModelStatusDto, UpdatePedagogicalModelDto,
        },
        router::AppState,
    },
    presentation::middleware::auth::AuthExtractor,
};

pub async fn list_pedagogical_models(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiQuery(params): ApiQuery<PedagogicalModelListParams>,
) -> Result<Json<Vec<PedagogicalModelDto>>, PedagogicalModelsHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let query = params
        .into_query(!is_admin)
        .map_err(PedagogicalModelsHttpError::BadRequest)?;
    Ok(Json(
        state
            .service
            .list_pedagogical_models(&query)
            .await?
            .into_iter()
            .map(PedagogicalModelDto::from)
            .collect(),
    ))
}

pub async fn get_pedagogical_model(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<PedagogicalModelDto>, PedagogicalModelsHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let model = state
        .service
        .find_pedagogical_model(id)
        .await?
        .filter(|model| is_admin || model.active)
        .ok_or(PedagogicalModelsHttpError::NotFound)?;
    Ok(Json(model.into()))
}

pub async fn create_pedagogical_model(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiJson(payload): ApiJson<CreatePedagogicalModelDto>,
) -> Result<(StatusCode, Json<PedagogicalModelDto>), PedagogicalModelsHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(PedagogicalModelsHttpError::BadRequest)?;
    Ok((
        StatusCode::CREATED,
        Json(
            state
                .service
                .create_pedagogical_model(&command)
                .await?
                .into(),
        ),
    ))
}

pub async fn update_pedagogical_model(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<UpdatePedagogicalModelDto>,
) -> Result<Json<PedagogicalModelDto>, PedagogicalModelsHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(PedagogicalModelsHttpError::BadRequest)?;
    Ok(Json(
        state
            .service
            .update_pedagogical_model(id, &command)
            .await?
            .into(),
    ))
}

pub async fn set_pedagogical_model_status(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<PedagogicalModelStatusDto>,
) -> Result<Json<PedagogicalModelDto>, PedagogicalModelsHttpError> {
    authorize_admin(&state, &user)?;
    Ok(Json(
        state
            .service
            .set_pedagogical_model_active(id, payload.active)
            .await?
            .into(),
    ))
}

pub async fn delete_pedagogical_model(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, PedagogicalModelsHttpError> {
    authorize_admin(&state, &user)?;
    state.service.delete_pedagogical_model(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn authorize_reader(state: &AppState, user: &AuthUser) -> Result<bool, PedagogicalModelsHttpError> {
    let is_admin = user.has_permission(&state.admin_permission_id);
    if is_admin || user.has_permission(&state.teacher_permission_id) {
        Ok(is_admin)
    } else {
        Err(PedagogicalModelsHttpError::Forbidden)
    }
}

fn authorize_admin(state: &AppState, user: &AuthUser) -> Result<(), PedagogicalModelsHttpError> {
    if user.has_permission(&state.admin_permission_id) {
        Ok(())
    } else {
        Err(PedagogicalModelsHttpError::Forbidden)
    }
}

pub enum PedagogicalModelsHttpError {
    BadRequest(String),
    Forbidden,
    NotFound,
    Conflict(String),
    Repository,
}

impl From<RepositoryError> for PedagogicalModelsHttpError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound,
            RepositoryError::DuplicateKey => {
                Self::Conflict("A pedagogical model with this code already exists.".to_string())
            }
            RepositoryError::EntityInUse => Self::Conflict(
                "The pedagogical model is referenced by activity categories.".to_string(),
            ),
            error => {
                tracing::error!("Pedagogical model operation failed: {error}");
                Self::Repository
            }
        }
    }
}

impl IntoResponse for PedagogicalModelsHttpError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::BadRequest(error) => (StatusCode::BAD_REQUEST, error),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Forbidden.".to_string()),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "Pedagogical model not found.".to_string(),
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
