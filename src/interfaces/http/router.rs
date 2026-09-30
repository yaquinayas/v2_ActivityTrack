use std::sync::Arc;

use axum::{
    Router,
    extract::FromRef,
    http::{
        HeaderValue, Method, StatusCode,
        header::{AUTHORIZATION, CONTENT_TYPE},
    },
    routing::{get, patch, post},
};
use tower_http::cors::CorsLayer;

use crate::{
    application::auth::TokenValidator,
    infrastructure::persistence::postgres::persistence_service::PersistenceService,
    interfaces::http::{
        academic_period_types_handler::{
            create_academic_period_type, delete_academic_period_type, get_academic_period_type,
            list_academic_period_types, set_academic_period_type_status,
            update_academic_period_type,
        },
        academic_periods_handler::{
            create_academic_period, delete_academic_period, get_academic_period,
            list_academic_periods, set_academic_period_status, update_academic_period,
        },
        activity_availabilities_handler::{
            create_activity_availability, delete_activity_availability, get_activity_availability,
            list_activity_availabilities, set_activity_availability_status,
        },
        activity_catalog_entries_handler::{
            create_activity_catalog_entry, delete_activity_catalog_entry,
            get_activity_catalog_entry, list_activity_catalog_entries,
            set_activity_catalog_entry_status,
        },
        activity_categories_handler::{
            create_activity_category, delete_activity_category, get_activity_category,
            list_activity_categories, set_activity_category_status, update_activity_category,
        },
        activity_definitions_handler::{
            create_activity_definition, delete_activity_definition, get_activity_definition,
            list_activity_definitions, set_activity_definition_status, update_activity_definition,
        },
        activity_events_handler::process_activity_events,
        activity_sessions_handler::{
            get_active_activity_session, get_activity_session_detail, list_activity_sessions,
        },
        activity_suggestions_handler::{
            create_activity_suggestion, get_activity_suggestion, list_activity_suggestions,
            remove_activity_suggestion, review_activity_suggestion, update_activity_suggestion,
        },
        courses_handler::{
            create_course, delete_course, get_course, list_courses, set_course_status,
            update_course,
        },
        groups_handler::{
            create_group, delete_group, get_group, list_groups, set_group_status, update_group,
        },
        http_error::error_response,
        onboarding_handler::{get_my_onboarding, update_my_onboarding},
        pedagogical_models_handler::{
            create_pedagogical_model, delete_pedagogical_model, get_pedagogical_model,
            list_pedagogical_models, set_pedagogical_model_status, update_pedagogical_model,
        },
        teachers_handler::{list_teachers, upsert_teacher},
        teaching_contexts_handler::{
            create_teaching_context, delete_teaching_context, get_teaching_context,
            list_my_teaching_contexts, list_teaching_contexts, set_teaching_context_status,
        },
    },
};

#[derive(Clone)]
pub struct AppState {
    pub service: Arc<PersistenceService>,
    pub token_validator: Arc<dyn TokenValidator>,
    pub teacher_permission_id: String,
    pub admin_permission_id: String,
}

impl AppState {
    pub fn new(
        service: Arc<PersistenceService>,
        token_validator: Arc<dyn TokenValidator>,
        teacher_permission_id: String,
        admin_permission_id: String,
    ) -> Self {
        Self {
            service,
            token_validator,
            teacher_permission_id,
            admin_permission_id,
        }
    }
}

impl FromRef<AppState> for Arc<dyn TokenValidator> {
    fn from_ref(state: &AppState) -> Self {
        Arc::clone(&state.token_validator)
    }
}

pub fn create_router(state: AppState) -> Router {
    let allowed_origin = std::env::var("CORS_ALLOWED_ORIGIN")
        .unwrap_or_else(|_| "http://localhost:5173".to_string());

    create_router_with_allowed_origin(state, &allowed_origin)
}

pub fn create_router_with_allowed_origin(state: AppState, allowed_origin: &str) -> Router {
    let allowed_origin = allowed_origin
        .parse::<HeaderValue>()
        .expect("CORS_ALLOWED_ORIGIN must be a valid HTTP origin");

    let cors = CorsLayer::new()
        .allow_origin(allowed_origin)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([CONTENT_TYPE, AUTHORIZATION]);

    Router::new()
        .route("/health", get(health))
        .route(
            "/academic-period-types",
            get(list_academic_period_types).post(create_academic_period_type),
        )
        .route(
            "/academic-period-types/{id}",
            get(get_academic_period_type)
                .put(update_academic_period_type)
                .delete(delete_academic_period_type),
        )
        .route(
            "/academic-period-types/{id}/status",
            patch(set_academic_period_type_status),
        )
        .route(
            "/academic-periods",
            get(list_academic_periods).post(create_academic_period),
        )
        .route(
            "/academic-periods/{id}",
            get(get_academic_period)
                .put(update_academic_period)
                .delete(delete_academic_period),
        )
        .route(
            "/academic-periods/{id}/status",
            patch(set_academic_period_status),
        )
        .route("/courses", get(list_courses).post(create_course))
        .route(
            "/courses/{id}",
            get(get_course).put(update_course).delete(delete_course),
        )
        .route("/courses/{id}/status", patch(set_course_status))
        .route("/groups", get(list_groups).post(create_group))
        .route(
            "/groups/{id}",
            get(get_group).put(update_group).delete(delete_group),
        )
        .route("/groups/{id}/status", patch(set_group_status))
        .route(
            "/teaching-contexts",
            get(list_teaching_contexts).post(create_teaching_context),
        )
        .route(
            "/teaching-contexts/{id}",
            get(get_teaching_context).delete(delete_teaching_context),
        )
        .route(
            "/teaching-contexts/{id}/status",
            patch(set_teaching_context_status),
        )
        .route(
            "/users/me/teaching-contexts",
            get(list_my_teaching_contexts),
        )
        .route(
            "/pedagogical-models",
            get(list_pedagogical_models).post(create_pedagogical_model),
        )
        .route(
            "/pedagogical-models/{id}",
            get(get_pedagogical_model)
                .put(update_pedagogical_model)
                .delete(delete_pedagogical_model),
        )
        .route(
            "/pedagogical-models/{id}/status",
            patch(set_pedagogical_model_status),
        )
        .route(
            "/activity-categories",
            get(list_activity_categories).post(create_activity_category),
        )
        .route(
            "/activity-categories/{id}",
            get(get_activity_category)
                .put(update_activity_category)
                .delete(delete_activity_category),
        )
        .route(
            "/activity-categories/{id}/status",
            patch(set_activity_category_status),
        )
        .route(
            "/activity-catalog-entries",
            get(list_activity_catalog_entries).post(create_activity_catalog_entry),
        )
        .route(
            "/activity-catalog-entries/{id}",
            get(get_activity_catalog_entry).delete(delete_activity_catalog_entry),
        )
        .route(
            "/activity-catalog-entries/{id}/status",
            patch(set_activity_catalog_entry_status),
        )
        .route(
            "/activity-availabilities",
            get(list_activity_availabilities).post(create_activity_availability),
        )
        .route(
            "/activity-availabilities/{id}",
            get(get_activity_availability).delete(delete_activity_availability),
        )
        .route(
            "/activity-availabilities/{id}/status",
            patch(set_activity_availability_status),
        )
        .route("/activity-events/batch", post(process_activity_events))
        .route(
            "/activity-definitions",
            get(list_activity_definitions).post(create_activity_definition),
        )
        .route(
            "/activity-definitions/{id}",
            get(get_activity_definition)
                .put(update_activity_definition)
                .delete(delete_activity_definition),
        )
        .route(
            "/activity-definitions/{id}/status",
            patch(set_activity_definition_status),
        )
        .route("/activity-sessions", get(list_activity_sessions))
        .route(
            "/activity-sessions/active",
            get(get_active_activity_session),
        )
        .route(
            "/activity-sessions/{session_id}",
            get(get_activity_session_detail),
        )
        .route(
            "/users/me/onboarding",
            get(get_my_onboarding).patch(update_my_onboarding),
        )
        .route("/teachers", get(list_teachers))
        .route("/teachers/{teacher_id}", axum::routing::put(upsert_teacher))
        .route(
            "/activity-suggestions",
            get(list_activity_suggestions).post(create_activity_suggestion),
        )
        .route(
            "/activity-suggestions/{id}",
            get(get_activity_suggestion)
                .patch(update_activity_suggestion)
                .delete(remove_activity_suggestion),
        )
        .route(
            "/activity-suggestions/{id}/review",
            patch(review_activity_suggestion),
        )
        .fallback(not_found)
        .with_state(state)
        .layer(cors)
}

async fn health() -> StatusCode {
    StatusCode::OK
}

async fn not_found() -> axum::response::Response {
    error_response(StatusCode::NOT_FOUND, "Route not found.")
}
