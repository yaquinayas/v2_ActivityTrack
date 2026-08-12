use std::sync::Arc;

use axum::{
    Router,
    http::{HeaderValue, Method, StatusCode, header::CONTENT_TYPE},
    routing::{get, post},
};
use tower_http::cors::CorsLayer;

use crate::{
    infrastructure::persistence::postgres::persistence_service::PersistenceService,
    interfaces::http::activity_events_handler::process_activity_events,
};

pub fn create_router(service: Arc<PersistenceService>) -> Router {
    let allowed_origin = std::env::var("CORS_ALLOWED_ORIGIN")
        .unwrap_or_else(|_| "http://localhost:5173".to_string());

    create_router_with_allowed_origin(service, &allowed_origin)
}

pub fn create_router_with_allowed_origin(
    service: Arc<PersistenceService>,
    allowed_origin: &str,
) -> Router {
    let allowed_origin = allowed_origin
        .parse::<HeaderValue>()
        .expect("CORS_ALLOWED_ORIGIN must be a valid HTTP origin");

    let cors = CorsLayer::new()
        .allow_origin(allowed_origin)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([CONTENT_TYPE]);

    Router::new()
        .route("/health", get(health))
        .route("/activity-events/batch", post(process_activity_events))
        .with_state(service)
        .layer(cors)
}

async fn health() -> StatusCode {
    StatusCode::OK
}
