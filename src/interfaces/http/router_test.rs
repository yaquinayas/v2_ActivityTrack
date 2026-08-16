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
    application::auth::{AuthError, TokenValidator},
    domain::auth::AuthUser,
    infrastructure::persistence::postgres::persistence_service::PersistenceService,
    interfaces::http::router::{AppState, create_router, create_router_with_allowed_origin},
};

const VALID_TOKEN: &str = "valid-token";
const TEACHER_PERMISSION_ID: &str = "61817bfd-4f48-4084-ba52-c6edb040d9f7";
const ADMIN_PERMISSION_ID: &str = "3306fb9e-0ec3-4acd-9ca1-b21a8ed388ff";

struct TestTokenValidator {
    user: AuthUser,
}

impl TokenValidator for TestTokenValidator {
    fn validate(&self, token: &str) -> Result<AuthUser, AuthError> {
        if token == VALID_TOKEN {
            Ok(self.user.clone())
        } else {
            Err(AuthError::InvalidToken)
        }
    }
}

fn app_state(pool: PgPool, teacher_id: Uuid, permissions: Vec<String>) -> AppState {
    AppState::new(
        Arc::new(PersistenceService::new(pool)),
        Arc::new(TestTokenValidator {
            user: AuthUser {
                user_id: teacher_id,
                email: "teacher@example.com".to_string(),
                perms: permissions,
            },
        }),
        TEACHER_PERMISSION_ID.to_string(),
        ADMIN_PERMISSION_ID.to_string(),
    )
}

fn test_router() -> axum::Router {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://localhost/activity_tracking_router_test")
        .unwrap();

    create_router(app_state(
        pool,
        Uuid::new_v4(),
        vec![TEACHER_PERMISSION_ID.to_string()],
    ))
}

async fn postgres_test_context(teacher_id: Uuid) -> (PgPool, axum::Router) {
    dotenvy::dotenv().ok();

    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to the PostgreSQL test database");
    let router = create_router(app_state(
        pool.clone(),
        teacher_id,
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));

    (pool, router)
}

fn json_request(value: Value) -> Request<Body> {
    Request::post("/activity-events/batch")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {VALID_TOKEN}"))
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
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::from(
                    r#"{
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
async fn batch_route_requires_bearer_token() {
    let response = test_router()
        .oneshot(
            Request::post("/activity-events/batch")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"events":[]}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn batch_route_requires_teacher_or_admin_permission() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://localhost/activity_tracking_router_test")
        .unwrap();
    let router = create_router(app_state(pool, Uuid::new_v4(), Vec::new()));

    let response = router
        .oneshot(json_request(json!({ "events": [] })))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn batch_route_accepts_cors_preflight_for_configured_origin() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://localhost/activity_tracking_router_test")
        .unwrap();
    let router = create_router_with_allowed_origin(
        app_state(
            pool,
            Uuid::new_v4(),
            vec![TEACHER_PERMISSION_ID.to_string()],
        ),
        "http://localhost:5173",
    );

    let response = router
        .oneshot(
            Request::builder()
                .method("OPTIONS")
                .uri("/activity-events/batch")
                .header("origin", "http://localhost:5173")
                .header("access-control-request-method", "POST")
                .header(
                    "access-control-request-headers",
                    "content-type,authorization",
                )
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
    assert!(
        response.headers()["access-control-allow-headers"]
            .to_str()
            .unwrap()
            .contains("authorization")
    );
}

#[tokio::test]
async fn batch_route_persists_a_valid_batch() {
    let teacher_id = Uuid::new_v4();
    let (pool, router) = postgres_test_context(teacher_id).await;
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

    let session: (Uuid, String, Option<i64>) = sqlx::query_as(
        "SELECT teacher_id, state, total_duration_seconds FROM activity_sessions WHERE id = $1",
    )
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

    assert_eq!(session.0, teacher_id);
    assert_eq!(session.1, "Completed");
    assert_eq!(session.2, Some(30 * 60));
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
    let teacher_id = Uuid::new_v4();
    let (pool, router) = postgres_test_context(teacher_id).await;
    let session_id = Uuid::new_v4();
    let event_id = Uuid::new_v4();
    let device_id = format!("test-http-{}", Uuid::new_v4());
    let started_at = Utc::now();
    let request = json!({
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
    let teacher_id = Uuid::new_v4();
    let (pool, router) = postgres_test_context(teacher_id).await;
    let session_id = Uuid::new_v4();
    let device_id = format!("test-http-{}", Uuid::new_v4());
    let started_at = Utc::now();
    let request = json!({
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
