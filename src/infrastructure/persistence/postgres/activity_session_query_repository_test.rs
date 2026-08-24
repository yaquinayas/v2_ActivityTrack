use chrono::{Duration, Utc};
use serde_json::json;
use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    application::activity::activity_session_query_repository::{
        ActivitySessionHistoryQuery, ActivitySessionQueryRepository,
    },
    domain::activity::session_state::SessionState,
    infrastructure::persistence::postgres::activity_session_query_repository::SqlxActivitySessionQueryRepository,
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

#[tokio::test]
async fn queries_history_active_session_and_detail_by_teacher() {
    let pool = test_pool().await;
    let repository = SqlxActivitySessionQueryRepository::new(pool.clone());
    let teacher_id = Uuid::new_v4();
    let other_teacher_id = Uuid::new_v4();
    let completed_session_id = Uuid::new_v4();
    let active_session_id = Uuid::new_v4();
    let other_session_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();
    let event_id = Uuid::new_v4();
    let device_id = format!("query-device-{}", Uuid::new_v4());
    let activity_definition_id = Uuid::new_v4();
    let started_at = Utc::now() - Duration::hours(2);
    let active_started_at = Utc::now() - Duration::minutes(20);
    let teaching_context_id = Uuid::nil();
    let academic_period_id = Uuid::parse_str("00000000-0000-0000-0000-000000000102").unwrap();
    let course_id = Uuid::parse_str("00000000-0000-0000-0000-000000000103").unwrap();
    let group_id = Uuid::parse_str("00000000-0000-0000-0000-000000000104").unwrap();

    sqlx::query(
        r#"
        INSERT INTO activity_definitions
            (id, code, name, active, created_at, updated_at)
        VALUES ($1, $2, 'Query test activity', true, $3, $3)
        "#,
    )
    .bind(activity_definition_id)
    .bind(format!("query-test-{activity_definition_id}"))
    .bind(started_at)
    .execute(&pool)
    .await
    .unwrap();

    for (id, owner, state, start, end, duration) in [
        (
            completed_session_id,
            teacher_id,
            "Completed",
            started_at,
            Some(started_at + Duration::hours(1)),
            Some(3600_i64),
        ),
        (
            active_session_id,
            teacher_id,
            "Started",
            active_started_at,
            None,
            None,
        ),
        (
            other_session_id,
            other_teacher_id,
            "Completed",
            started_at + Duration::minutes(10),
            Some(started_at + Duration::minutes(40)),
            Some(1800_i64),
        ),
    ] {
        sqlx::query(
            r#"
            INSERT INTO activity_sessions
                (id, teacher_id, teaching_context_id, state, started_at, ended_at,
                 total_duration_seconds, version, created_at, updated_at)
            VALUES ($1, $2, '00000000-0000-0000-0000-000000000000',
                    $3, $4, $5, $6, 1, $4, $4)
            "#,
        )
        .bind(id)
        .bind(owner)
        .bind(state)
        .bind(start)
        .bind(end)
        .bind(duration)
        .execute(&pool)
        .await
        .unwrap();
    }

    sqlx::query(
        r#"
        INSERT INTO activity_segments
            (id, session_id, activity_definition_id, started_at, ended_at,
             notes, version, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, 'Query notes', 1, $4, $5)
        "#,
    )
    .bind(segment_id)
    .bind(completed_session_id)
    .bind(activity_definition_id)
    .bind(started_at)
    .bind(started_at + Duration::hours(1))
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        r#"
        INSERT INTO activity_events
            (id, session_id, device_id, sequence_number, event_type,
             occurred_at, payload_json, metadata_json, created_at)
        VALUES ($1, $2, $3, 1, 'SessionStarted',
                $4, $5, '{}'::jsonb, $4)
        "#,
    )
    .bind(event_id)
    .bind(completed_session_id)
    .bind(device_id)
    .bind(started_at)
    .bind(json!({}))
    .execute(&pool)
    .await
    .unwrap();

    let history = repository
        .list(&ActivitySessionHistoryQuery {
            teacher_id: Some(teacher_id),
            academic_period_id: None,
            course_id: None,
            group_id: None,
            teaching_context_id: None,
            state: None,
            started_from: None,
            started_to: None,
            limit: 20,
            offset: 0,
        })
        .await
        .unwrap();

    assert_eq!(history.len(), 2);
    assert_eq!(history[0].id, active_session_id);
    assert!(
        history
            .iter()
            .all(|session| session.teacher_id == teacher_id)
    );
    assert!(
        history
            .iter()
            .all(|session| session.teaching_context_id == teaching_context_id)
    );

    let academic_history = repository
        .list(&ActivitySessionHistoryQuery {
            teacher_id: Some(teacher_id),
            academic_period_id: Some(academic_period_id),
            course_id: Some(course_id),
            group_id: Some(group_id),
            teaching_context_id: Some(teaching_context_id),
            state: None,
            started_from: None,
            started_to: None,
            limit: 20,
            offset: 0,
        })
        .await
        .unwrap();
    assert_eq!(academic_history.len(), 2);

    let all_history = repository
        .list(&ActivitySessionHistoryQuery {
            teacher_id: None,
            academic_period_id: None,
            course_id: None,
            group_id: None,
            teaching_context_id: None,
            state: None,
            started_from: None,
            started_to: None,
            limit: 100,
            offset: 0,
        })
        .await
        .unwrap();
    assert!(
        all_history
            .iter()
            .any(|session| session.id == other_session_id)
    );

    let completed = repository
        .list(&ActivitySessionHistoryQuery {
            teacher_id: Some(teacher_id),
            academic_period_id: None,
            course_id: None,
            group_id: None,
            teaching_context_id: None,
            state: Some(SessionState::Completed),
            started_from: Some(started_at - Duration::minutes(1)),
            started_to: Some(started_at + Duration::minutes(1)),
            limit: 1,
            offset: 0,
        })
        .await
        .unwrap();

    assert_eq!(completed.len(), 1);
    assert_eq!(completed[0].id, completed_session_id);
    assert_eq!(completed[0].segment_count, 1);

    let active = repository
        .find_active_by_teacher(teacher_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(active.id, active_session_id);

    let detail = repository
        .find_detail(completed_session_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(detail.teacher_id, teacher_id);
    assert_eq!(detail.teaching_context_id, teaching_context_id);
    assert_eq!(detail.period.id, academic_period_id);
    assert_eq!(detail.course.id, course_id);
    assert_eq!(detail.group.id, group_id);
    assert_eq!(detail.segments.len(), 1);
    assert_eq!(detail.segments[0].activity_name, "Query test activity");
    assert_eq!(detail.events.len(), 1);
    assert_eq!(detail.events[0].id, event_id);

    sqlx::query("DELETE FROM activity_sessions WHERE id = ANY($1)")
        .bind(vec![
            completed_session_id,
            active_session_id,
            other_session_id,
        ])
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM activity_definitions WHERE id = $1")
        .bind(activity_definition_id)
        .execute(&pool)
        .await
        .unwrap();
}
