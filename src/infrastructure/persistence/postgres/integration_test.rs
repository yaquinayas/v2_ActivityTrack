use chrono::{Duration, Utc};
use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    application::activity::process_activity_events_request::ProcessActivityEventsRequest,
    domain::activity::activity_event::{
        ActivityEvent, ActivityEventMetadata, ActivityEventPayload,
    },
    infrastructure::persistence::postgres::persistence_service::PersistenceService,
};

async fn test_pool() -> PgPool {
    dotenvy::dotenv().ok();

    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");

    PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to the PostgreSQL test database")
}

fn event(
    id: Uuid,
    session_id: Uuid,
    device_id: &str,
    sequence_number: i64,
    occurred_at: chrono::DateTime<Utc>,
    payload: ActivityEventPayload,
) -> ActivityEvent {
    ActivityEvent {
        session_id,
        metadata: ActivityEventMetadata {
            id,
            device_id: device_id.to_string(),
            sequence_number,
            occurred_at,
        },
        payload,
    }
}

async fn delete_session(pool: &PgPool, session_id: Uuid) {
    sqlx::query("DELETE FROM activity_sessions WHERE id = $1")
        .bind(session_id)
        .execute(pool)
        .await
        .expect("Could not clean up the test session");
}

#[tokio::test]
async fn process_activity_events_commits_session_segment_and_events() {
    let pool = test_pool().await;
    let service = PersistenceService::new(pool.clone());
    let teacher_id = Uuid::new_v4();
    let session_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();
    let activity_definition_id = Uuid::new_v4();
    let device_id = format!("test-{}", Uuid::new_v4());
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
    .bind(format!("test-{}", activity_definition_id))
    .bind("Integration test activity")
    .bind(started_at)
    .execute(&pool)
    .await
    .expect("Could not create the test activity definition");

    let request = ProcessActivityEventsRequest {
        teacher_id,
        events: vec![
            event(
                Uuid::new_v4(),
                session_id,
                &device_id,
                1,
                started_at,
                ActivityEventPayload::SessionStarted,
            ),
            event(
                Uuid::new_v4(),
                session_id,
                &device_id,
                2,
                activity_started_at,
                ActivityEventPayload::ActivityStarted {
                    segment_id,
                    activity_definition_id,
                },
            ),
            event(
                Uuid::new_v4(),
                session_id,
                &device_id,
                3,
                completed_at,
                ActivityEventPayload::SessionCompleted,
            ),
        ],
    };

    let response = service
        .process_activity_events(request)
        .await
        .expect("The valid batch should be committed");

    let session = sqlx::query_as::<_, (String, Option<i64>, i32)>(
        r#"
        SELECT state, total_duration_seconds, version
        FROM activity_sessions
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .expect("The session should have been persisted");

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

    assert_eq!(response.accepted.len(), 3);
    assert_eq!(session.0, "Completed");
    assert_eq!(session.1, Some(30 * 60));
    assert_eq!(session.2, 3);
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
async fn process_activity_events_rolls_back_session_when_event_insert_fails() {
    let pool = test_pool().await;
    let service = PersistenceService::new(pool.clone());
    let seed_session_id = Uuid::new_v4();
    let new_session_id = Uuid::new_v4();
    let teacher_id = Uuid::new_v4();
    let device_id = format!("test-{}", Uuid::new_v4());
    let occurred_at = Utc::now();

    sqlx::query(
        r#"
        INSERT INTO activity_sessions
            (id, teacher_id, state, started_at, ended_at,
             total_duration_seconds, version, created_at, updated_at)
        VALUES
            ($1, $2, 'Started', $3, NULL, NULL, 1, $3, $3)
        "#,
    )
    .bind(seed_session_id)
    .bind(teacher_id)
    .bind(occurred_at)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        r#"
        INSERT INTO activity_events
            (id, session_id, device_id, sequence_number, event_type,
             occurred_at, payload_json, metadata_json, created_at)
        VALUES
            ($1, $2, $3, 1, 'SessionStarted', $4, '{}'::jsonb, '{}'::jsonb, $4)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(seed_session_id)
    .bind(&device_id)
    .bind(occurred_at)
    .execute(&pool)
    .await
    .unwrap();

    let request = ProcessActivityEventsRequest {
        teacher_id,
        events: vec![event(
            Uuid::new_v4(),
            new_session_id,
            &device_id,
            1,
            occurred_at + Duration::seconds(1),
            ActivityEventPayload::SessionStarted,
        )],
    };

    let result = service.process_activity_events(request).await;

    assert!(result.is_err());

    let new_session_exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM activity_sessions WHERE id = $1)")
            .bind(new_session_id)
            .fetch_one(&pool)
            .await
            .unwrap();

    assert!(!new_session_exists);

    delete_session(&pool, seed_session_id).await;
}
