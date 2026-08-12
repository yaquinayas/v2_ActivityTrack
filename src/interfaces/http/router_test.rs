use std::sync::Arc;

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use chrono::{Duration, Utc};
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tower::ServiceExt;
use uuid::Uuid;

use crate::{
    infrastructure::persistence::postgres::persistence_service::PersistenceService,
    interfaces::http::router::{create_router, create_router_with_allowed_origin},
};

fn test_router() -> axum::Router {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://localhost/activity_tracking_router_test")
        .unwrap();

    create_router(Arc::new(PersistenceService::new(pool)))
}

async fn postgres_test_context() -> (PgPool, axum::Router) {
    dotenvy::dotenv().ok();

    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to the PostgreSQL test database");
    let router = create_router(Arc::new(PersistenceService::new(pool.clone())));

    (pool, router)
}

fn json_request(value: Value) -> Request<Body> {
    Request::post("/activity-events/batch")
        .header("content-type", "application/json")
        .body(Body::from(value.to_string()))
        .unwrap()
}

async fn response_json(response: axum::response::Response) -> Value {
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}

async fn delete_session(pool: &PgPool, session_id: Uuid) {
    sqlx::query("DELETE FROM activity_sessions WHERE id = $1")
        .bind(session_id)
        .execute(pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn batch_route_rejects_unknown_event_type() {
    let response = test_router()
        .oneshot(
            Request::post("/activity-events/batch")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{
                        "teacher_id":"6ba7b810-9dad-11d1-80b4-00c04fd430c8",
                        "events":[{
                            "event_id":"6ba7b811-9dad-11d1-80b4-00c04fd430c8",
                            "session_id":"6ba7b812-9dad-11d1-80b4-00c04fd430c8",
                            "device_id":"device-1",
                            "sequence_number":1,
                            "occurred_at":"2026-08-12T14:00:00Z",
                            "event_type":"UnknownEvent"
                        }]
                    }"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn unknown_route_returns_not_found() {
    let response = test_router()
        .oneshot(Request::get("/unknown").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert!(serde_json::from_slice::<Value>(&body).is_err());
}

#[tokio::test]
async fn health_route_returns_ok_without_database_access() {
    let response = test_router()
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn batch_route_accepts_cors_preflight_for_configured_origin() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://localhost/activity_tracking_router_test")
        .unwrap();
    let router = create_router_with_allowed_origin(
        Arc::new(PersistenceService::new(pool)),
        "http://localhost:5173",
    );

    let response = router
        .oneshot(
            Request::builder()
                .method("OPTIONS")
                .uri("/activity-events/batch")
                .header("origin", "http://localhost:5173")
                .header("access-control-request-method", "POST")
                .header("access-control-request-headers", "content-type")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()["access-control-allow-origin"],
        "http://localhost:5173"
    );
    assert!(
        response.headers()["access-control-allow-methods"]
            .to_str()
            .unwrap()
            .contains("POST")
    );
    assert!(
        response.headers()["access-control-allow-headers"]
            .to_str()
            .unwrap()
            .contains("content-type")
    );
}

#[tokio::test]
async fn batch_route_persists_a_valid_batch() {
    let (pool, router) = postgres_test_context().await;
    let teacher_id = Uuid::new_v4();
    let session_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();
    let activity_definition_id = Uuid::new_v4();
    let device_id = format!("test-http-{}", Uuid::new_v4());
    let started_at = Utc::now();
    let activity_started_at = started_at + Duration::minutes(5);
    let completed_at = started_at + Duration::minutes(35);

    sqlx::query(
        r#"
        INSERT INTO activity_definitions
            (id, code, name, active, created_at, updated_at)
        VALUES
            ($1, $2, $3, true, $4, $4)
        "#,
    )
    .bind(activity_definition_id)
    .bind(format!("test-http-{}", activity_definition_id))
    .bind("HTTP integration test activity")
    .bind(started_at)
    .execute(&pool)
    .await
    .unwrap();

    let request = json!({
        "teacher_id": teacher_id,
        "events": [
            {
                "event_id": Uuid::new_v4(),
                "session_id": session_id,
                "device_id": device_id,
                "sequence_number": 1,
                "occurred_at": started_at,
                "event_type": "SessionStarted"
            },
            {
                "event_id": Uuid::new_v4(),
                "session_id": session_id,
                "device_id": device_id,
                "sequence_number": 2,
                "occurred_at": activity_started_at,
                "event_type": "ActivityStarted",
                "segment_id": segment_id,
                "activity_definition_id": activity_definition_id
            },
            {
                "event_id": Uuid::new_v4(),
                "session_id": session_id,
                "device_id": device_id,
                "sequence_number": 3,
                "occurred_at": completed_at,
                "event_type": "SessionCompleted"
            }
        ]
    });

    let response = router.oneshot(json_request(request)).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body = response_json(response).await;
    assert_eq!(body["accepted"].as_array().unwrap().len(), 3);
    assert_eq!(body["ignored"].as_array().unwrap().len(), 0);
    assert_eq!(body["rejected"].as_array().unwrap().len(), 0);

    let session: (String, Option<i64>) =
        sqlx::query_as("SELECT state, total_duration_seconds FROM activity_sessions WHERE id = $1")
            .bind(session_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let segment_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM activity_segments WHERE session_id = $1")
            .bind(session_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let event_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM activity_events WHERE session_id = $1")
            .bind(session_id)
            .fetch_one(&pool)
            .await
            .unwrap();

    assert_eq!(session.0, "Completed");
    assert_eq!(session.1, Some(30 * 60));
    assert_eq!(segment_count, 1);
    assert_eq!(event_count, 3);

    delete_session(&pool, session_id).await;
    sqlx::query("DELETE FROM activity_definitions WHERE id = $1")
        .bind(activity_definition_id)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn batch_route_returns_ignored_when_event_id_is_repeated() {
    let (pool, router) = postgres_test_context().await;
    let teacher_id = Uuid::new_v4();
    let session_id = Uuid::new_v4();
    let event_id = Uuid::new_v4();
    let device_id = format!("test-http-{}", Uuid::new_v4());
    let started_at = Utc::now();
    let request = json!({
        "teacher_id": teacher_id,
        "events": [{
            "event_id": event_id,
            "session_id": session_id,
            "device_id": device_id,
            "sequence_number": 1,
            "occurred_at": started_at,
            "event_type": "SessionStarted"
        }]
    });

    let first = router
        .clone()
        .oneshot(json_request(request.clone()))
        .await
        .unwrap();
    let second = router.oneshot(json_request(request)).await.unwrap();

    assert_eq!(first.status(), StatusCode::OK);
    assert_eq!(second.status(), StatusCode::OK);

    let body = response_json(second).await;
    assert_eq!(body["accepted"].as_array().unwrap().len(), 0);
    assert_eq!(body["ignored"], json!([event_id]));

    let event_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM activity_events WHERE id = $1")
        .bind(event_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(event_count, 1);

    delete_session(&pool, session_id).await;
}

#[tokio::test]
async fn batch_route_returns_bad_request_and_rolls_back_invalid_batch() {
    let (pool, router) = postgres_test_context().await;
    let teacher_id = Uuid::new_v4();
    let session_id = Uuid::new_v4();
    let device_id = format!("test-http-{}", Uuid::new_v4());
    let started_at = Utc::now();
    let request = json!({
        "teacher_id": teacher_id,
        "events": [
            {
                "event_id": Uuid::new_v4(),
                "session_id": session_id,
                "device_id": device_id,
                "sequence_number": 1,
                "occurred_at": started_at,
                "event_type": "SessionStarted"
            },
            {
                "event_id": Uuid::new_v4(),
                "session_id": session_id,
                "device_id": device_id,
                "sequence_number": 2,
                "occurred_at": started_at + Duration::minutes(1),
                "event_type": "ActivityDeleted",
                "segment_id": Uuid::new_v4()
            }
        ]
    });

    let response = router.oneshot(json_request(request)).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let body = response_json(response).await;
    assert!(!body["error"].as_str().unwrap().is_empty());

    let session_exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM activity_sessions WHERE id = $1)")
            .bind(session_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let event_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM activity_events WHERE session_id = $1")
            .bind(session_id)
            .fetch_one(&pool)
            .await
            .unwrap();

    assert!(!session_exists);
    assert_eq!(event_count, 0);
}
