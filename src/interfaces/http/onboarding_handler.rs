use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::{
    domain::activity::repository_error::RepositoryError,
    interfaces::http::{
        onboarding_dto::{TeacherOnboardingDto, UpdateOnboardingDto},
        router::AppState,
    },
    presentation::middleware::auth::AuthExtractor,
};

pub async fn get_my_onboarding(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
) -> Result<Json<TeacherOnboardingDto>, OnboardingHttpError> {
    authorize_teacher(&state, &user)?;
    let onboarding = state
        .service
        .get_or_create_teacher_onboarding(user.user_id)
        .await?;

    Ok(Json(onboarding.into()))
}

pub async fn update_my_onboarding(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    Json(payload): Json<UpdateOnboardingDto>,
) -> Result<Json<TeacherOnboardingDto>, OnboardingHttpError> {
    authorize_teacher(&state, &user)?;
    payload
        .validate()
        .map_err(OnboardingHttpError::BadRequest)?;
    let onboarding = state
        .service
        .complete_teacher_onboarding(user.user_id)
        .await?;

    Ok(Json(onboarding.into()))
}

fn authorize_teacher(
    state: &AppState,
    user: &crate::domain::auth::AuthUser,
) -> Result<(), OnboardingHttpError> {
    if user.has_permission(&state.teacher_permission_id) {
        Ok(())
    } else {
        Err(OnboardingHttpError::Forbidden)
    }
}

pub enum OnboardingHttpError {
    BadRequest(String),
    Forbidden,
    Repository,
}

impl From<RepositoryError> for OnboardingHttpError {
    fn from(error: RepositoryError) -> Self {
        tracing::error!("Teacher onboarding operation failed: {error}");
        Self::Repository
    }
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

impl IntoResponse for OnboardingHttpError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::BadRequest(error) => (StatusCode::BAD_REQUEST, error),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Forbidden.".to_string()),
            Self::Repository => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error.".to_string(),
            ),
        };

        (status, Json(ErrorResponse { error })).into_response()
    }
}
