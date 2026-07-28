use chrono::{Duration, Utc};
use uuid::Uuid;

use super::{
    activity_event::{
        ActivityEvent,
        ActivityEventMetadata,
        ActivityEventPayload,
    },
    activity_session::ActivitySession,
    session_state::SessionState,
};

#[test]
fn my_first_test() {
    assert_eq!(2 + 2, 4);
}


//helpers
fn metadata(
    occurred_at: chrono::DateTime<Utc>,
) -> ActivityEventMetadata {
    ActivityEventMetadata {
        id: Uuid::new_v4(),
        device_id: "device-1".to_string(),
        sequence_number: 1,
        occurred_at,
    }
}

fn session_started_event(
    occurred_at: chrono::DateTime<Utc>,
) -> ActivityEvent {
    ActivityEvent {
        metadata: metadata(occurred_at),
        payload: ActivityEventPayload::SessionStarted,
    }
}

fn activity_started_event(
    occurred_at: chrono::DateTime<Utc>,
    segment_id: Uuid,
    activity_definition_id: Uuid,
) -> ActivityEvent {
    ActivityEvent {
        metadata: metadata(occurred_at),
        payload: ActivityEventPayload::ActivityStarted {
            segment_id,
            activity_definition_id,
        },
    }
}

fn session_completed_event(
    occurred_at: chrono::DateTime<Utc>,
) -> ActivityEvent {
    ActivityEvent {
        metadata: metadata(occurred_at),
        payload: ActivityEventPayload::SessionCompleted,
    }
}

//fin helpers


#[test]
fn session_started_initializes_session() {
    let teacher_id = Uuid::new_v4();

    let session_id = Uuid::new_v4();

    let started_at = Utc::now();

    let mut session =
        ActivitySession::new(
            session_id,
            teacher_id,
        );

    session
    .apply(
        session_started_event(
            started_at,
        ),
    )
    .unwrap();

    assert_eq!(session.state, SessionState::Started);

    assert_eq!(session.started_at, started_at);

    assert_eq!(session.version, 1);

    assert!(session.segments.is_empty());

    assert_eq!(session.total_duration_seconds, None);

}