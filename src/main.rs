use std::sync::Arc;

use sqlx::postgres::PgPoolOptions;

mod application;
mod domain;
mod infrastructure;
mod interfaces;

use infrastructure::persistence::postgres::persistence_service::PersistenceService;
use interfaces::http::router::create_router;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be defined");
    let server_address = match std::env::var("PORT") {
        Ok(port) => format!("0.0.0.0:{port}"),
        Err(_) => std::env::var("SERVER_ADDRESS").unwrap_or_else(|_| "127.0.0.1:3000".to_string()),
    };

    let pool = PgPoolOptions::new()
        .connect(&database_url)
        .await
        .expect("Could not connect to PostgreSQL");

    let listener = tokio::net::TcpListener::bind(&server_address)
        .await
        .expect("Could not bind the HTTP server");

    let app = create_router(Arc::new(PersistenceService::new(pool)));

    axum::serve(listener, app)
        .await
        .expect("HTTP server failed");
}
