use std::sync::Arc;

use sqlx::postgres::PgPoolOptions;

mod application;
mod domain;
mod infrastructure;
mod interfaces;
mod presentation;

use application::auth::TokenValidator;
use infrastructure::auth::jwt::JwtRs256Validator;
use infrastructure::persistence::postgres::persistence_service::PersistenceService;
use interfaces::http::router::{AppState, create_router};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be defined");
    let teacher_permission_id = std::env::var("TEACHER_PERMISSION_ID")
        .unwrap_or_else(|_| "61817bfd-4f48-4084-ba52-c6edb040d9f7".to_string());
    let admin_permission_id = std::env::var("ADMIN_PERMISSION_ID")
        .unwrap_or_else(|_| "3306fb9e-0ec3-4acd-9ca1-b21a8ed388ff".to_string());
    let server_address = match std::env::var("PORT") {
        Ok(port) => format!("0.0.0.0:{port}"),
        Err(_) => {
            let host = std::env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
            let port = std::env::var("APP_PORT").unwrap_or_else(|_| "8080".to_string());
            format!("{host}:{port}")
        }
    };

    let pool = PgPoolOptions::new()
        .connect(&database_url)
        .await
        .expect("Could not connect to PostgreSQL");

    let listener = tokio::net::TcpListener::bind(&server_address)
        .await
        .expect("Could not bind the HTTP server");

    let public_pem_path =
        std::env::var("JWT_PUBLIC_PEM_PATH").unwrap_or_else(|_| "./keys/public.pem".to_string());
    let public_pem = std::fs::read(&public_pem_path)
        .unwrap_or_else(|error| panic!("Failed to read public key at {public_pem_path}: {error}"));
    let token_validator: Arc<dyn TokenValidator> =
        Arc::new(JwtRs256Validator::from_pem(&public_pem).expect("Failed to parse public key"));
    let app = create_router(AppState::new(
        Arc::new(PersistenceService::new(pool)),
        token_validator,
        teacher_permission_id,
        admin_permission_id,
    ));

    axum::serve(listener, app)
        .await
        .expect("HTTP server failed");
}
