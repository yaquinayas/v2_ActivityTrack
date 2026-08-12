use std::sync::Arc;

use axum::{Router, routing::post};

use crate::{
    infrastructure::persistence::postgres::persistence_service::PersistenceService,
    interfaces::http::activity_events_handler::process_activity_events,
};

pub fn create_router(service: Arc<PersistenceService>) -> Router {
    Router::new()
        .route("/activity-events/batch", post(process_activity_events))
        .with_state(service)
}
