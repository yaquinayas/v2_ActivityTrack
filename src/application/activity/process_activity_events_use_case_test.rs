use uuid::Uuid;
use chrono::{Utc, Duration};

use crate::application::activity::{
{
    process_activity_events_use_case::ProcessActivityEventsUseCase,
    process_activity_events_request::ProcessActivityEventsRequest,
},
    errors::ApplicationError,
};
use crate::application::activity::tests::{
    in_memory_activity_session_repository::InMemoryActivitySessionRepository,
    in_memory_activity_event_repository::InMemoryActivityEventRepository,
};

use crate::domain::activity::{
    activity_event::{
        ActivityEvent,
        ActivityEventMetadata,
        ActivityEventPayload,
    },
    session_state::SessionState,
};

/* Helpers */
fn activity_started_event(
    session_id: Uuid,
    occurred_at: chrono::DateTime<Utc>,
    segment_id: Uuid,
    activity_definition_id: Uuid,
) -> ActivityEvent {
    ActivityEvent {
        session_id,
        metadata: metadata(occurred_at),
        payload: ActivityEventPayload::ActivityStarted {
            segment_id,
            activity_definition_id,
        },
    }
}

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

fn activity_edited_event(
    session_id: Uuid,
    occurred_at: chrono::DateTime<Utc>,
    segment_id: Uuid,
    activity_definition_id: Uuid,
    started_at: chrono::DateTime<Utc>,
    ended_at: chrono::DateTime<Utc>,
    notes: Option<String>,
) -> ActivityEvent {
    ActivityEvent {
        session_id,
        metadata: metadata(occurred_at),
        payload: ActivityEventPayload::ActivityEdited {
            segment_id,
            activity_definition_id,
            started_at,
            ended_at,
            notes,
        },
    }
}

fn session_started_event(
    session_id: Uuid,
    occurred_at: chrono::DateTime<Utc>,
) -> ActivityEvent {
    ActivityEvent {
        session_id,
        metadata: metadata(occurred_at),
        payload: ActivityEventPayload::SessionStarted,
    }
}

fn session_completed_event(
    session_id: Uuid,
    occurred_at: chrono::DateTime<Utc>,
) -> ActivityEvent {
    ActivityEvent {
        session_id,
        metadata: metadata(occurred_at),
        payload: ActivityEventPayload::SessionCompleted,
    }
}

/*End Helpers */
#[test]
fn execute_returns_error_when_batch_is_empty() {
    let session_repository =
    InMemoryActivitySessionRepository::new();

    let event_repository =
        InMemoryActivityEventRepository::new();

    let use_case =
        ProcessActivityEventsUseCase::new(
            session_repository,
            event_repository,
        );

    let request =
        ProcessActivityEventsRequest {
            teacher_id: Uuid::new_v4(),
            events: Vec::new(),
        };

    let result =
        use_case.execute(request);

    assert!(result.is_err());

    assert_eq!(
        result.unwrap_err(),
        ApplicationError::EmptyBatch,
    );
}

#[test]
fn execute_returns_error_when_first_event_is_not_session_started() {

    let teacher_id = Uuid::new_v4();
    let session_id = Uuid::new_v4();
    let activity_definition_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();
    let occurred_at = Utc::now();

    let event = activity_started_event(
        session_id,
        occurred_at,
        segment_id,
        activity_definition_id,
    );

    let request = ProcessActivityEventsRequest {
        teacher_id,
        events: vec![event],
    };

    let session_repository =
        InMemoryActivitySessionRepository::new();

    let event_repository =
        InMemoryActivityEventRepository::new();

    let use_case =
        ProcessActivityEventsUseCase::new(
            session_repository,
            event_repository,
        );


    let result = use_case.execute(request);

    assert!(result.is_err());

    assert_eq!(
        result.unwrap_err(),
        ApplicationError::SessionNotFound,
    );
}

#[test]
fn execute_fails_entire_batch_when_one_event_is_invalid() {

    let session_repository =
        InMemoryActivitySessionRepository::new();

    let event_repository =
        InMemoryActivityEventRepository::new();

    let session_repo_clone = session_repository.clone();
    let event_repo_clone = event_repository.clone();


    let use_case =
        ProcessActivityEventsUseCase::new(
            session_repo_clone,
            event_repo_clone,
        );

    let teacher_id = Uuid::new_v4();

    let session_id = Uuid::new_v4();

    let activity_definition_id = Uuid::new_v4();

    let missing_segment_id = Uuid::new_v4();

    let started_at =
        Utc::now();

    let activity_started_at =
        started_at + Duration::minutes(5);

    let edited_at =
        started_at + Duration::minutes(10);

    let request =
        ProcessActivityEventsRequest {

            teacher_id,

            events: vec![

                session_started_event(
                    session_id,
                    started_at,
                ),

                activity_started_event(
                    session_id,
                    activity_started_at,
                    Uuid::new_v4(),
                    activity_definition_id,
                ),

                activity_edited_event(
                    session_id,
                    edited_at,
                    missing_segment_id,
                    activity_definition_id,
                    activity_started_at,
                    edited_at,
                    None,
                ),
            ],
        };

    let result =
        use_case.execute(request);

    assert!(result.is_err());

    assert_eq!(
        session_repository.len(),
        0,
    );

    assert_eq!(
        event_repository.len(),
        0,
    );
}

#[test]
fn execute_processes_multiple_sessions_in_same_batch() {
    let teacher_id = Uuid::new_v4();
    let session_a = Uuid::new_v4();
    let session_b = Uuid::new_v4();
    let base = Utc::now();

    let session_repository =
        InMemoryActivitySessionRepository::new();

    let event_repository =
        InMemoryActivityEventRepository::new();

    let session_repo_clone = session_repository.clone();
    let event_repo_clone = event_repository.clone();


    let use_case =
        ProcessActivityEventsUseCase::new(
            session_repo_clone,
            event_repo_clone,
        );

    let request = ProcessActivityEventsRequest {
        teacher_id,
        events: vec![

            session_started_event(
                session_a,
                base,
            ),

            session_started_event(
                session_b,
                base + Duration::minutes(5),
            ),

            session_completed_event(
                session_a,
                base + Duration::minutes(10),
            ),

            session_completed_event(
                session_b,
                base + Duration::minutes(20),
            ),
        ],
    };

    let response =
        use_case
            .execute(request)
            .unwrap();
    assert_eq!(
        response.accepted.len(),
        4,
    );
    assert!(response.ignored.is_empty());
    assert!(response.rejected.is_empty());
    assert_eq!(
        session_repository.len(),
        2,
    );
    assert_eq!(
        event_repository.len(),
        4,
    );

    //validar sesión A
    let session =
        session_repository
            .get(session_a)
            .unwrap();

    assert_eq!(
        session.state,
        SessionState::Completed,
    );

    //validar sesión B
    let session =
        session_repository
            .get(session_b)
            .unwrap();

    assert_eq!(
        session.state,
        SessionState::Completed,
    );
}