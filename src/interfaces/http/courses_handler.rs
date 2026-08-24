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
        courses_dto::{
            CourseDto, CourseListParams, CourseStatusDto, CreateCourseDto, UpdateCourseDto,
        },
        extractors::{ApiJson, ApiPath, ApiQuery},
        http_error::error_response,
        router::AppState,
    },
    presentation::middleware::auth::AuthExtractor,
};

pub async fn list_courses(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiQuery(params): ApiQuery<CourseListParams>,
) -> Result<Json<Vec<CourseDto>>, CoursesHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let query = params
        .into_query(!is_admin)
        .map_err(CoursesHttpError::BadRequest)?;
    let courses = state.service.list_courses(&query).await?;
    Ok(Json(courses.into_iter().map(CourseDto::from).collect()))
}

pub async fn get_course(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<CourseDto>, CoursesHttpError> {
    let is_admin = authorize_reader(&state, &user)?;
    let course = state
        .service
        .find_course(id)
        .await?
        .ok_or(CoursesHttpError::NotFound)?;
    if !is_admin && !course.active {
        return Err(CoursesHttpError::NotFound);
    }
    Ok(Json(course.into()))
}

pub async fn create_course(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiJson(payload): ApiJson<CreateCourseDto>,
) -> Result<(StatusCode, Json<CourseDto>), CoursesHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(CoursesHttpError::BadRequest)?;
    let course = state.service.create_course(&command).await?;
    Ok((StatusCode::CREATED, Json(course.into())))
}

pub async fn update_course(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<UpdateCourseDto>,
) -> Result<Json<CourseDto>, CoursesHttpError> {
    authorize_admin(&state, &user)?;
    let command = payload
        .into_command()
        .map_err(CoursesHttpError::BadRequest)?;
    Ok(Json(
        state.service.update_course(id, &command).await?.into(),
    ))
}

pub async fn set_course_status(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(payload): ApiJson<CourseStatusDto>,
) -> Result<Json<CourseDto>, CoursesHttpError> {
    authorize_admin(&state, &user)?;
    Ok(Json(
        state
            .service
            .set_course_active(id, payload.active)
            .await?
            .into(),
    ))
}

pub async fn delete_course(
    State(state): State<AppState>,
    AuthExtractor(user): AuthExtractor,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<StatusCode, CoursesHttpError> {
    authorize_admin(&state, &user)?;
    state.service.delete_course(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

fn authorize_reader(state: &AppState, user: &AuthUser) -> Result<bool, CoursesHttpError> {
    let is_admin = user.has_permission(&state.admin_permission_id);
    if is_admin || user.has_permission(&state.teacher_permission_id) {
        Ok(is_admin)
    } else {
        Err(CoursesHttpError::Forbidden)
    }
}

fn authorize_admin(state: &AppState, user: &AuthUser) -> Result<(), CoursesHttpError> {
    if user.has_permission(&state.admin_permission_id) {
        Ok(())
    } else {
        Err(CoursesHttpError::Forbidden)
    }
}

pub enum CoursesHttpError {
    BadRequest(String),
    Forbidden,
    NotFound,
    Conflict(String),
    Repository,
}

impl From<RepositoryError> for CoursesHttpError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound,
            RepositoryError::DuplicateKey => {
                Self::Conflict("A course with this code already exists.".to_string())
            }
            RepositoryError::EntityInUse => {
                Self::Conflict("The course is referenced by groups.".to_string())
            }
            error => {
                tracing::error!("Course operation failed: {error}");
                Self::Repository
            }
        }
    }
}

impl IntoResponse for CoursesHttpError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::BadRequest(error) => (StatusCode::BAD_REQUEST, error),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Forbidden.".to_string()),
            Self::NotFound => (StatusCode::NOT_FOUND, "Course not found.".to_string()),
            Self::Conflict(error) => (StatusCode::CONFLICT, error),
            Self::Repository => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error.".to_string(),
            ),
        };
        error_response(status, &error)
    }
}
