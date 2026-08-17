use chrono::{Duration, Utc};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::{
    application::activity::{
        activity_session_repository::ActivitySessionRepository,
        process_activity_events_request::ProcessActivityEventsRequest,
    },
    domain::activity::{
        activity_event::{ActivityEvent, ActivityEventMetadata, ActivityEventPayload},
        capture_mode::CaptureMode,
        session_state::SessionState,
    },
    infrastructure::persistence::postgres::{
        activity_session_repository::SqlxActivitySessionRepository,
        persistence_service::PersistenceService,
    },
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
                ActivityEventPayload::SessionStarted {
                    capture_mode: CaptureMode::Live,
                },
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
            ActivityEventPayload::SessionStarted {
                capture_mode: CaptureMode::Live,
            },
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

#[tokio::test]
async fn process_activity_events_persists_open_session_with_null_duration() {
    let pool = test_pool().await;
    let service = PersistenceService::new(pool.clone());
    let teacher_id = Uuid::new_v4();
    let session_id = Uuid::new_v4();
    let event_id = Uuid::new_v4();
    let device_id = format!("test-{}", Uuid::new_v4());
    let started_at = Utc::now();

    let request = ProcessActivityEventsRequest {
        teacher_id,
        events: vec![event(
            event_id,
            session_id,
            &device_id,
            1,
            started_at,
            ActivityEventPayload::SessionStarted {
                capture_mode: CaptureMode::Live,
            },
        )],
    };

    let response = service
        .process_activity_events(request)
        .await
        .expect("The open session should be committed");

    let session = sqlx::query_as::<_, (String, Option<chrono::DateTime<Utc>>, Option<i64>)>(
        r#"
        SELECT state, ended_at, total_duration_seconds
        FROM activity_sessions
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .expect("The open session should have been persisted");

    let event_exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM activity_events WHERE id = $1)")
            .bind(event_id)
            .fetch_one(&pool)
            .await
            .unwrap();

    assert_eq!(response.accepted, vec![event_id]);
    assert!(response.ignored.is_empty());
    assert_eq!(session.0, "Started");
    assert!(session.1.is_none());
    assert!(session.2.is_none());
    assert!(event_exists);

    delete_session(&pool, session_id).await;
}

#[tokio::test]
async fn process_activity_events_ignores_an_existing_event_id() {
    let pool = test_pool().await;
    let service = PersistenceService::new(pool.clone());
    let teacher_id = Uuid::new_v4();
    let session_id = Uuid::new_v4();
    let event_id = Uuid::new_v4();
    let device_id = format!("test-{}", Uuid::new_v4());
    let started_at = Utc::now();

    let first_request = ProcessActivityEventsRequest {
        teacher_id,
        events: vec![event(
            event_id,
            session_id,
            &device_id,
            1,
            started_at,
            ActivityEventPayload::SessionStarted {
                capture_mode: CaptureMode::Live,
            },
        )],
    };

    let first_response = service
        .process_activity_events(first_request)
        .await
        .expect("The first event should be committed");

    let second_request = ProcessActivityEventsRequest {
        teacher_id,
        events: vec![event(
            event_id,
            session_id,
            &device_id,
            1,
            started_at,
            ActivityEventPayload::SessionStarted {
                capture_mode: CaptureMode::Live,
            },
        )],
    };

    let second_response = service
        .process_activity_events(second_request)
        .await
        .expect("The duplicate event should be ignored");

    let session_version: i32 =
        sqlx::query_scalar("SELECT version FROM activity_sessions WHERE id = $1")
            .bind(session_id)
            .fetch_one(&pool)
            .await
            .unwrap();

    let event_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM activity_events WHERE id = $1")
        .bind(event_id)
        .fetch_one(&pool)
        .await
        .unwrap();

    assert_eq!(first_response.accepted, vec![event_id]);
    assert!(second_response.accepted.is_empty());
    assert_eq!(second_response.ignored, vec![event_id]);
    assert_eq!(session_version, 1);
    assert_eq!(event_count, 1);

    delete_session(&pool, session_id).await;
}

#[tokio::test]
async fn activity_session_repository_rehydrates_session_and_segments() {
    let pool = test_pool().await;
    let service = PersistenceService::new(pool.clone());
    let teacher_id = Uuid::new_v4();
    let session_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();
    let activity_definition_id = Uuid::new_v4();
    let device_id = format!("test-{}", Uuid::new_v4());
    let started_at = Utc::now();
    let segment_started_at = started_at + Duration::minutes(5);
    let segment_ended_at = started_at + Duration::minutes(25);
    let edited_at = segment_ended_at + Duration::minutes(1);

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
    .bind("Rehydration test activity")
    .bind(started_at)
    .execute(&pool)
    .await
    .unwrap();

    let request = ProcessActivityEventsRequest {
        teacher_id,
        events: vec![
            event(
                Uuid::new_v4(),
                session_id,
                &device_id,
                1,
                started_at,
                ActivityEventPayload::SessionStarted {
                    capture_mode: CaptureMode::Live,
                },
            ),
            event(
                Uuid::new_v4(),
                session_id,
                &device_id,
                2,
                edited_at,
                ActivityEventPayload::ActivityEdited {
                    segment_id,
                    activity_definition_id,
                    started_at: segment_started_at,
                    ended_at: segment_ended_at,
                    notes: Some("Rehydrated notes".to_string()),
                },
            ),
        ],
    };

    service
        .process_activity_events(request)
        .await
        .expect("The session should be persisted before rehydration");

    let transaction = Mutex::new(pool.begin().await.unwrap());
    let repository = SqlxActivitySessionRepository::new(&transaction);
    let session = repository
        .find_by_id(session_id)
        .await
        .unwrap()
        .expect("The repository should rehydrate the session");
    drop(repository);
    transaction.into_inner().rollback().await.unwrap();

    assert_eq!(session.id, session_id);
    assert_eq!(session.teacher_id, teacher_id);
    assert_eq!(session.state, SessionState::Started);
    assert_eq!(session.started_at, started_at);
    assert_eq!(session.total_duration_seconds, Some(20 * 60));
    assert_eq!(session.version, 2);
    assert_eq!(session.segments.len(), 1);

    let segment = &session.segments[0];
    assert_eq!(segment.id, segment_id);
    assert_eq!(segment.activity_definition_id, activity_definition_id);
    assert_eq!(segment.started_at, segment_started_at);
    assert_eq!(segment.ended_at, Some(segment_ended_at));
    assert_eq!(segment.notes.as_deref(), Some("Rehydrated notes"));

    delete_session(&pool, session_id).await;
    sqlx::query("DELETE FROM activity_definitions WHERE id = $1")
        .bind(activity_definition_id)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn second_batch_updates_session_segment_and_preserves_event_history() {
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
    .bind("Update test activity")
    .bind(started_at)
    .execute(&pool)
    .await
    .unwrap();

    let first_response = service
        .process_activity_events(ProcessActivityEventsRequest {
            teacher_id,
            events: vec![
                event(
                    Uuid::new_v4(),
                    session_id,
                    &device_id,
                    1,
                    started_at,
                    ActivityEventPayload::SessionStarted {
                        capture_mode: CaptureMode::Live,
                    },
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
            ],
        })
        .await
        .expect("The first batch should be committed");

    let second_response = service
        .process_activity_events(ProcessActivityEventsRequest {
            teacher_id,
            events: vec![event(
                Uuid::new_v4(),
                session_id,
                &device_id,
                3,
                completed_at,
                ActivityEventPayload::SessionCompleted,
            )],
        })
        .await
        .expect("The second batch should update the session");

    let session = sqlx::query_as::<_, (String, Option<chrono::DateTime<Utc>>, Option<i64>, i32)>(
        r#"
        SELECT state, ended_at, total_duration_seconds, version
        FROM activity_sessions
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let segments = sqlx::query_as::<_, (Uuid, Option<chrono::DateTime<Utc>>)>(
        "SELECT id, ended_at FROM activity_segments WHERE session_id = $1",
    )
    .bind(session_id)
    .fetch_all(&pool)
    .await
    .unwrap();

    let event_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM activity_events WHERE session_id = $1")
            .bind(session_id)
            .fetch_one(&pool)
            .await
            .unwrap();

    assert_eq!(first_response.accepted.len(), 2);
    assert_eq!(second_response.accepted.len(), 1);
    assert_eq!(session.0, "Completed");
    assert_eq!(session.1, Some(completed_at));
    assert_eq!(session.2, Some(30 * 60));
    assert_eq!(session.3, 3);
    assert_eq!(segments, vec![(segment_id, Some(completed_at))]);
    assert_eq!(event_count, 3);

    delete_session(&pool, session_id).await;
    sqlx::query("DELETE FROM activity_definitions WHERE id = $1")
        .bind(activity_definition_id)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn retrospective_session_can_be_cancelled_and_preserves_reason() {
    let pool = test_pool().await;
    let service = PersistenceService::new(pool.clone());
    let teacher_id = Uuid::new_v4();
    let session_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();
    let definition_id = Uuid::new_v4();
    let started_at = Utc::now() - Duration::days(1);
    let activity_started_at = started_at + Duration::minutes(5);
    let cancelled_at = started_at + Duration::minutes(25);
    let device_id = format!("cancelled-session-{}", Uuid::new_v4());

    sqlx::query("INSERT INTO activity_definitions (id, code, name) VALUES ($1, $2, $3)")
        .bind(definition_id)
        .bind(format!("CANCELLED_{}", Uuid::new_v4().simple()).to_uppercase())
        .bind("Cancelled session activity")
        .execute(&pool)
        .await
        .unwrap();

    service
        .process_activity_events(ProcessActivityEventsRequest {
            teacher_id,
            events: vec![
                event(
                    Uuid::new_v4(),
                    session_id,
                    &device_id,
                    1,
                    started_at,
                    ActivityEventPayload::SessionStarted {
                        capture_mode: CaptureMode::Retrospective,
                    },
                ),
                event(
                    Uuid::new_v4(),
                    session_id,
                    &device_id,
                    2,
                    activity_started_at,
                    ActivityEventPayload::ActivityStarted {
                        segment_id,
                        activity_definition_id: definition_id,
                    },
                ),
                event(
                    Uuid::new_v4(),
                    session_id,
                    &device_id,
                    3,
                    cancelled_at,
                    ActivityEventPayload::SessionCancelled {
                        reason: Some("Test session".to_string()),
                    },
                ),
            ],
        })
        .await
        .unwrap();

    let stored: (String, String, Option<chrono::DateTime<Utc>>, Option<i64>) = sqlx::query_as(
        r#"
        SELECT state, capture_mode, ended_at, total_duration_seconds
        FROM activity_sessions
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(stored.0, "Cancelled");
    assert_eq!(stored.1, "RETROSPECTIVE");
    assert_eq!(stored.2, Some(cancelled_at));
    assert_eq!(stored.3, Some(20 * 60));

    let reason: String = sqlx::query_scalar(
        r#"
        SELECT payload_json ->> 'reason'
        FROM activity_events
        WHERE session_id = $1 AND event_type = 'SessionCancelled'
        "#,
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(reason, "Test session");

    sqlx::query("DELETE FROM activity_sessions WHERE id = $1")
        .bind(session_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM activity_definitions WHERE id = $1")
        .bind(definition_id)
        .execute(&pool)
        .await
        .unwrap();
}
