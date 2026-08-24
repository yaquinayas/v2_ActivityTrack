use super::errors::ActivityDomainError;
use chrono::{Duration, TimeZone, Utc};
use uuid::Uuid;

use super::{
    activity_event::{ActivityEvent, ActivityEventMetadata, ActivityEventPayload},
    activity_session::ActivitySession,
    capture_mode::CaptureMode,
    session_state::SessionState,
};

#[test]
fn my_first_test() {
    assert_eq!(2 + 2, 4);
}

//helpers
fn metadata(occurred_at: chrono::DateTime<Utc>) -> ActivityEventMetadata {
    ActivityEventMetadata {
        id: Uuid::new_v4(),
        device_id: "device-1".to_string(),
        sequence_number: 1,
        occurred_at,
    }
}

fn session_started_event(session_id: Uuid, occurred_at: chrono::DateTime<Utc>) -> ActivityEvent {
    ActivityEvent {
        session_id,
        metadata: metadata(occurred_at),
        payload: ActivityEventPayload::SessionStarted {
            capture_mode: CaptureMode::Live,
            teaching_context_id: Uuid::nil(),
        },
    }
}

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

fn session_completed_event(session_id: Uuid, occurred_at: chrono::DateTime<Utc>) -> ActivityEvent {
    ActivityEvent {
        session_id,
        metadata: metadata(occurred_at),
        payload: ActivityEventPayload::SessionCompleted,
    }
}

fn session_cancelled_event(session_id: Uuid, occurred_at: chrono::DateTime<Utc>) -> ActivityEvent {
    ActivityEvent {
        session_id,
        metadata: metadata(occurred_at),
        payload: ActivityEventPayload::SessionCancelled {
            reason: Some("Test session".to_string()),
        },
    }
}

fn new_session() -> ActivitySession {
    //new(session, teacher,occurred_at)
    ActivitySession::new(
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::nil(),
        Utc::now(),
        CaptureMode::Live,
    )
}

#[test]
fn session_cancelled_closes_active_segment_and_preserves_duration() {
    let started_at = Utc.with_ymd_and_hms(2026, 8, 16, 14, 0, 0).unwrap();
    let activity_started_at = started_at + Duration::minutes(5);
    let cancelled_at = started_at + Duration::minutes(20);
    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, started_at))
        .unwrap();
    session
        .apply(activity_started_event(
            session_id,
            activity_started_at,
            Uuid::new_v4(),
            Uuid::new_v4(),
        ))
        .unwrap();
    session
        .apply(session_cancelled_event(session_id, cancelled_at))
        .unwrap();

    assert_eq!(session.state, SessionState::Cancelled);
    assert_eq!(session.ended_at, Some(cancelled_at));
    assert_eq!(session.segments[0].ended_at, Some(cancelled_at));
    assert_eq!(session.total_duration_seconds, Some(15 * 60));
}

#[test]
fn completed_session_cannot_be_cancelled() {
    let started_at = Utc::now();
    let completed_at = started_at + Duration::minutes(30);
    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, started_at))
        .unwrap();
    session
        .apply(session_completed_event(session_id, completed_at))
        .unwrap();

    let result = session.apply(session_cancelled_event(
        session_id,
        completed_at + Duration::minutes(1),
    ));
    assert_eq!(result.unwrap_err(), ActivityDomainError::SessionCompleted);
}

fn session_paused_event(session_id: Uuid, occurred_at: chrono::DateTime<Utc>) -> ActivityEvent {
    ActivityEvent {
        session_id,
        metadata: metadata(occurred_at),
        payload: ActivityEventPayload::SessionPaused,
    }
}
fn session_resumed_event(
    session_id: Uuid,
    occurred_at: chrono::DateTime<Utc>,
    segment_id: Uuid,
    activity_definition_id: Option<Uuid>,
) -> ActivityEvent {
    ActivityEvent {
        session_id,
        metadata: metadata(occurred_at),
        payload: ActivityEventPayload::SessionResumed {
            segment_id,
            activity_definition_id,
        },
    }
}

/*helpers edited */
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

fn activity_deleted_event(
    session_id: Uuid,
    occurred_at: chrono::DateTime<Utc>,
    segment_id: Uuid,
) -> ActivityEvent {
    ActivityEvent {
        session_id,
        metadata: metadata(occurred_at),
        payload: ActivityEventPayload::ActivityDeleted { segment_id },
    }
}

fn session_edited_event(
    session_id: Uuid,
    occurred_at: chrono::DateTime<Utc>,
    started_at: chrono::DateTime<Utc>,
    ended_at: chrono::DateTime<Utc>,
) -> ActivityEvent {
    ActivityEvent {
        session_id,
        metadata: metadata(occurred_at),
        payload: ActivityEventPayload::SessionEdited {
            started_at,
            ended_at,
        },
    }
}

//fin helpers

/*Test
* Se crea exactamente un segmento.
* El segment_id es el enviado por el cliente.
* La actividad es la correcta.
* El segmento queda abierto (ended_at == None).
* La versión del agregado pasó de 1 a 2.

*/
#[test]
fn session_started_initializes_session() {
    //let started_at = Utc::now();
    let started_at = Utc.with_ymd_and_hms(2026, 1, 15, 8, 0, 0).unwrap();

    let activity_at = started_at + Duration::minutes(5);

    let activity_definition_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();

    let mut session = new_session();
    let session_id = session.id;
    session
        .apply(session_started_event(session_id, started_at))
        .unwrap();

    session
        .apply(activity_started_event(
            session_id,
            activity_at,
            segment_id,
            activity_definition_id,
        ))
        .unwrap();

    assert_eq!(session.segments.len(), 1);

    let segment = &session.segments[0];

    assert_eq!(segment.id, segment_id);
    assert_eq!(segment.activity_definition_id, activity_definition_id);
    assert_eq!(segment.started_at, activity_at);
    assert!(segment.ended_at.is_none());
    assert_eq!(session.version, 2);
}

/*
* ✅ El primer segmento quedó cerrado.
* ✅ El segundo quedó abierto.
* ✅ El primero terminó exactamente cuando inició el segundo.
* ✅ No existe un instante con dos segmentos abiertos.
* ✅ La versión pasó de 2 → 3.
*/
#[test]
fn activity_started_closes_previous_segment() {
    let started_at = Utc.with_ymd_and_hms(2026, 1, 15, 8, 0, 0).unwrap();

    let first_activity_at = started_at + Duration::minutes(5);
    let second_activity_at = started_at + Duration::minutes(30);

    let first_segment_id = Uuid::new_v4();
    let second_segment_id = Uuid::new_v4();

    let first_activity = Uuid::new_v4();
    let second_activity = Uuid::new_v4();

    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, started_at))
        .unwrap();

    session
        .apply(activity_started_event(
            session_id,
            first_activity_at,
            first_segment_id,
            first_activity,
        ))
        .unwrap();

    session
        .apply(activity_started_event(
            session_id,
            second_activity_at,
            second_segment_id,
            second_activity,
        ))
        .unwrap();

    assert_eq!(session.segments.len(), 2);

    let first = &session.segments[0];
    let second = &session.segments[1];

    assert_eq!(first.id, first_segment_id);
    assert_eq!(first.activity_definition_id, first_activity);
    assert_eq!(first.started_at, first_activity_at);
    assert_eq!(first.ended_at, Some(second_activity_at));

    assert_eq!(second.id, second_segment_id);
    assert_eq!(second.activity_definition_id, second_activity);
    assert_eq!(second.started_at, second_activity_at);
    assert_eq!(second.ended_at, None);

    assert_eq!(session.version, 3);
}

/*
El agregado crea un nuevo segmento reutilizando la última actividad, sin reabrir el segmento anterior.
*/

#[test]
fn session_paused_closes_active_segment() {
    let started_at = Utc.with_ymd_and_hms(2026, 1, 15, 8, 0, 0).unwrap();

    let activity_at = started_at + Duration::minutes(5);
    let paused_at = started_at + Duration::minutes(45);

    let activity_definition_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();

    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, started_at))
        .unwrap();

    session
        .apply(activity_started_event(
            session_id,
            activity_at,
            segment_id,
            activity_definition_id,
        ))
        .unwrap();

    session
        .apply(session_paused_event(session_id, paused_at))
        .unwrap();

    assert_eq!(session.state, SessionState::Paused);

    assert_eq!(session.segments.len(), 1);

    let segment = &session.segments[0];

    assert_eq!(segment.id, segment_id);
    assert_eq!(segment.started_at, activity_at);
    assert_eq!(segment.ended_at, Some(paused_at));

    assert_eq!(session.total_duration_seconds, Some(40 * 60));

    assert_eq!(session.version, 3);
}
/*
Al reanudar una sesión nunca se reabre el segmento anterior. Siempre se crea un segmento nuevo.
*/
#[test]
fn session_resumed_reopens_last_activity() {
    let started_at = Utc.with_ymd_and_hms(2026, 1, 15, 8, 0, 0).unwrap();

    let activity_at = started_at + Duration::minutes(5);
    let paused_at = started_at + Duration::minutes(30);
    let resumed_at = started_at + Duration::minutes(45);

    let activity_definition_id = Uuid::new_v4();

    let first_segment_id = Uuid::new_v4();
    let resumed_segment_id = Uuid::new_v4();

    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, started_at))
        .unwrap();

    session
        .apply(activity_started_event(
            session_id,
            activity_at,
            first_segment_id,
            activity_definition_id,
        ))
        .unwrap();

    session
        .apply(session_paused_event(session_id, paused_at))
        .unwrap();

    session
        .apply(session_resumed_event(
            session_id,
            resumed_at,
            resumed_segment_id,
            None,
        ))
        .unwrap();

    assert_eq!(session.state, SessionState::Started);

    assert_eq!(session.segments.len(), 2);

    let first = &session.segments[0];
    let second = &session.segments[1];

    assert_eq!(first.id, first_segment_id);
    assert_eq!(first.activity_definition_id, activity_definition_id);
    assert_eq!(first.started_at, activity_at);
    assert_eq!(first.ended_at, Some(paused_at));

    assert_eq!(second.id, resumed_segment_id);
    assert_eq!(second.activity_definition_id, activity_definition_id);
    assert_eq!(second.started_at, resumed_at);
    assert_eq!(second.ended_at, None);

    assert_eq!(session.version, 4);
}

/*
el evento SessionResumed trae un activity_definition_id.
*/

#[test]
fn session_resumed_with_new_activity_creates_new_segment() {
    let started_at = Utc.with_ymd_and_hms(2026, 1, 15, 8, 0, 0).unwrap();

    let activity_at = started_at + Duration::minutes(5);
    let paused_at = started_at + Duration::minutes(30);
    let resumed_at = started_at + Duration::minutes(45);

    let first_activity = Uuid::new_v4();
    let second_activity = Uuid::new_v4();

    let first_segment_id = Uuid::new_v4();
    let resumed_segment_id = Uuid::new_v4();

    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, started_at))
        .unwrap();

    session
        .apply(activity_started_event(
            session_id,
            activity_at,
            first_segment_id,
            first_activity,
        ))
        .unwrap();

    session
        .apply(session_paused_event(session_id, paused_at))
        .unwrap();

    session
        .apply(session_resumed_event(
            session_id,
            resumed_at,
            resumed_segment_id,
            Some(second_activity),
        ))
        .unwrap();

    assert_eq!(session.state, SessionState::Started);

    assert_eq!(session.segments.len(), 2);

    let first = &session.segments[0];
    let second = &session.segments[1];

    assert_eq!(first.activity_definition_id, first_activity);
    assert_eq!(first.ended_at, Some(paused_at));

    assert_eq!(second.id, resumed_segment_id);
    assert_eq!(second.activity_definition_id, second_activity);
    assert_eq!(second.started_at, resumed_at);
    assert_eq!(second.ended_at, None);

    assert_eq!(session.version, 4);
}

/*
el agregado debe:

* ✅ cerrar el segmento activo;
* ✅ marcar la sesión como Completed;
* ✅ establecer ended_at;
* ✅ recalcular total_duration_seconds;
* ✅ incrementar la versión.

 */

#[test]
fn session_completed_closes_active_segment_and_calculates_duration() {
    let started_at = Utc.with_ymd_and_hms(2026, 1, 15, 8, 0, 0).unwrap();

    let activity_at = started_at + Duration::minutes(5);
    let completed_at = started_at + Duration::hours(2);

    let activity_definition_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();

    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, started_at))
        .unwrap();

    session
        .apply(activity_started_event(
            session_id,
            activity_at,
            segment_id,
            activity_definition_id,
        ))
        .unwrap();

    session
        .apply(session_completed_event(session_id, completed_at))
        .unwrap();

    assert_eq!(session.state, SessionState::Completed);

    assert_eq!(session.ended_at, Some(completed_at));
    //comprobando duración de la sesión
    assert_eq!(session.total_duration_seconds, Some(115 * 60));

    assert_eq!(session.segments.len(), 1);

    let segment = &session.segments[0];

    assert_eq!(segment.id, segment_id);
    assert_eq!(segment.started_at, activity_at);
    assert_eq!(segment.ended_at, Some(completed_at));

    assert_eq!(session.version, 3);
}

//TEST EDITED
/*
* ✅ No se modifica el estado (Completed).
* ✅ Se agrega un nuevo segmento.
* ✅ Se recalcula la duración total.
* ✅ Se incrementa la versión.
* ✅ No hay solapamientos.
 */
#[test]
fn activity_edited_creates_new_segment() {
    let session_started_at = Utc.with_ymd_and_hms(2026, 1, 15, 8, 0, 0).unwrap();

    let session_completed_at = session_started_at + Duration::hours(2);

    let segment_started_at = session_started_at + Duration::minutes(20);
    let segment_ended_at = session_started_at + Duration::minutes(80);

    let activity_definition_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();

    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, session_started_at))
        .unwrap();

    session
        .apply(session_completed_event(session_id, session_completed_at))
        .unwrap();

    session
        .apply(activity_edited_event(
            session_id,
            session_completed_at + Duration::minutes(5),
            segment_id,
            activity_definition_id,
            segment_started_at,
            segment_ended_at,
            Some("Clase".to_string()),
        ))
        .unwrap();

    assert_eq!(session.segments.len(), 1);

    let segment = &session.segments[0];

    assert_eq!(segment.id, segment_id);
    assert_eq!(segment.activity_definition_id, activity_definition_id);
    assert_eq!(segment.started_at, segment_started_at);
    assert_eq!(segment.ended_at, Some(segment_ended_at));
    assert_eq!(segment.notes.as_deref(), Some("Clase"));

    assert_eq!(
        session.total_duration_seconds,
        Some((segment_ended_at - segment_started_at).num_seconds())
    );

    assert_eq!(session.version, 3);
}

/*
Esperamos que el segmento no se reemplace, sino que se modifique.
*/

#[test]
fn activity_edited_updates_existing_segment() {
    let session_started_at = Utc.with_ymd_and_hms(2026, 1, 15, 8, 0, 0).unwrap();

    let activity_started_at = session_started_at + Duration::minutes(10);
    let session_completed_at = session_started_at + Duration::hours(2);

    let edited_started_at = session_started_at + Duration::minutes(20);
    let edited_ended_at = session_started_at + Duration::minutes(90);

    let original_activity = Uuid::new_v4();
    let edited_activity = Uuid::new_v4();

    let segment_id = Uuid::new_v4();

    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, session_started_at))
        .unwrap();

    session
        .apply(activity_started_event(
            session_id,
            activity_started_at,
            segment_id,
            original_activity,
        ))
        .unwrap();

    session
        .apply(session_completed_event(session_id, session_completed_at))
        .unwrap();

    session
        .apply(activity_edited_event(
            session_id,
            session_completed_at + Duration::minutes(5),
            segment_id,
            edited_activity,
            edited_started_at,
            edited_ended_at,
            Some("Actividad editada".to_string()),
        ))
        .unwrap();

    assert_eq!(session.segments.len(), 1);

    let segment = &session.segments[0];

    assert_eq!(segment.id, segment_id);
    assert_eq!(segment.activity_definition_id, edited_activity);
    assert_eq!(segment.started_at, edited_started_at);
    assert_eq!(segment.ended_at, Some(edited_ended_at));
    assert_eq!(segment.notes.as_deref(), Some("Actividad editada"));

    assert_eq!(
        session.total_duration_seconds,
        Some((edited_ended_at - edited_started_at).num_seconds())
    );

    assert_eq!(session.version, 4);
}

/*
Eliminar un segmento sin modificar estado, started_at, ended_at
*/
#[test]
fn activity_deleted_removes_segment() {
    let session_started_at = Utc.with_ymd_and_hms(2026, 1, 15, 8, 0, 0).unwrap();

    let activity_started_at = session_started_at + Duration::minutes(10);
    let session_completed_at = session_started_at + Duration::hours(2);

    let activity_definition_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();

    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, session_started_at))
        .unwrap();

    session
        .apply(activity_started_event(
            session_id,
            activity_started_at,
            segment_id,
            activity_definition_id,
        ))
        .unwrap();

    session
        .apply(session_completed_event(session_id, session_completed_at))
        .unwrap();

    session
        .apply(activity_deleted_event(
            session_id,
            session_completed_at + Duration::minutes(5),
            segment_id,
        ))
        .unwrap();

    assert!(session.segments.is_empty());

    assert_eq!(session.total_duration_seconds, Some(0));

    assert_eq!(session.version, 4);
}

#[test]
fn session_edited_updates_time_range() {
    let original_started_at = Utc.with_ymd_and_hms(2026, 1, 15, 8, 0, 0).unwrap();

    let activity_started_at = original_started_at + Duration::minutes(20);

    let original_completed_at = original_started_at + Duration::hours(2);

    let edited_started_at = original_started_at - Duration::minutes(10);

    let edited_completed_at = original_completed_at + Duration::minutes(30);

    let activity_definition_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();

    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, original_started_at))
        .unwrap();

    session
        .apply(activity_started_event(
            session_id,
            activity_started_at,
            segment_id,
            activity_definition_id,
        ))
        .unwrap();

    session
        .apply(session_completed_event(session_id, original_completed_at))
        .unwrap();

    session
        .apply(session_edited_event(
            session_id,
            original_completed_at + Duration::minutes(5),
            edited_started_at,
            edited_completed_at,
        ))
        .unwrap();

    assert_eq!(session.started_at, edited_started_at);

    assert_eq!(session.ended_at, Some(edited_completed_at));

    assert_eq!(session.segments.len(), 1);

    let segment = &session.segments[0];

    assert_eq!(segment.started_at, activity_started_at);
    assert_eq!(segment.ended_at, Some(original_completed_at));

    assert_eq!(
        session.total_duration_seconds,
        Some((original_completed_at - activity_started_at).num_seconds())
    );

    assert_eq!(session.version, 4);
}

/*Este test no aplica
#[test]
fn activity_edited_fails_when_segment_not_found() {
*/

#[test]
fn activity_deleted_fails_when_segment_not_found() {
    let started_at = Utc.with_ymd_and_hms(2026, 1, 15, 8, 0, 0).unwrap();

    let completed_at = started_at + Duration::hours(1);

    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, started_at))
        .unwrap();

    session
        .apply(session_completed_event(session_id, completed_at))
        .unwrap();

    let result = session.apply(activity_deleted_event(
        session_id,
        completed_at + Duration::minutes(1),
        Uuid::new_v4(),
    ));

    assert!(result.is_err());

    assert_eq!(result.unwrap_err(), ActivityDomainError::SegmentNotFound,);

    assert!(session.segments.is_empty());

    assert_eq!(session.version, 2);
}

#[test]
fn activity_edited_fails_when_segments_overlap() {
    let session_started_at = Utc.with_ymd_and_hms(2026, 1, 15, 8, 0, 0).unwrap();

    let session_completed_at = session_started_at + Duration::hours(2);

    let first_segment_id = Uuid::new_v4();
    let second_segment_id = Uuid::new_v4();

    let first_activity = Uuid::new_v4();
    let second_activity = Uuid::new_v4();

    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, session_started_at))
        .unwrap();

    // Primer segmento
    session
        .apply(activity_edited_event(
            session_id,
            session_completed_at + Duration::minutes(1),
            first_segment_id,
            first_activity,
            session_started_at + Duration::minutes(10),
            session_started_at + Duration::minutes(50),
            None,
        ))
        .unwrap();

    // Segundo segmento
    session
        .apply(activity_edited_event(
            session_id,
            session_completed_at + Duration::minutes(2),
            second_segment_id,
            second_activity,
            session_started_at + Duration::minutes(60),
            session_started_at + Duration::minutes(90),
            None,
        ))
        .unwrap();

    // Intentamos editar el segundo para que se cruce con el primero.
    let result = session.apply(activity_edited_event(
        session_id,
        session_completed_at + Duration::minutes(3),
        second_segment_id,
        second_activity,
        session_started_at + Duration::minutes(40),
        session_started_at + Duration::minutes(80),
        None,
    ));

    assert!(result.is_err());

    assert_eq!(result.unwrap_err(), ActivityDomainError::SegmentOverlap,);
    //se valida si el evento falla, el estado no cambia
    assert_eq!(session.segments.len(), 2);

    assert_eq!(session.version, 3);
}

#[test]
fn activity_edited_fails_when_invalid_time_range() {
    let session_started_at = Utc.with_ymd_and_hms(2026, 1, 15, 8, 0, 0).unwrap();

    let session_completed_at = session_started_at + Duration::hours(2);

    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, session_started_at))
        .unwrap();

    session
        .apply(session_completed_event(session_id, session_completed_at))
        .unwrap();

    let result = session.apply(activity_edited_event(
        session_id,
        session_completed_at + Duration::minutes(1),
        Uuid::new_v4(),
        Uuid::new_v4(),
        session_started_at + Duration::minutes(40),
        session_started_at + Duration::minutes(40),
        None,
    ));

    assert!(result.is_err());

    assert_eq!(
        result.unwrap_err(),
        ActivityDomainError::InvalidSegmentRange,
    );

    assert!(session.segments.is_empty());

    assert_eq!(session.version, 2);
}

#[test]
fn session_edited_fails_when_segment_outside_session() {
    let session_started_at = Utc.with_ymd_and_hms(2026, 1, 15, 8, 0, 0).unwrap();

    let activity_started_at = session_started_at + Duration::minutes(20);

    let session_completed_at = session_started_at + Duration::hours(2);

    let edited_started_at = session_started_at + Duration::minutes(30);

    let activity_definition_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();

    let mut session = new_session();
    let session_id = session.id;

    session
        .apply(session_started_event(session_id, session_started_at))
        .unwrap();

    session
        .apply(activity_started_event(
            session_id,
            activity_started_at,
            segment_id,
            activity_definition_id,
        ))
        .unwrap();

    session
        .apply(session_completed_event(session_id, session_completed_at))
        .unwrap();

    let result = session.apply(session_edited_event(
        session_id,
        session_completed_at + Duration::minutes(5),
        edited_started_at,
        session_completed_at,
    ));

    assert!(result.is_err());

    assert_eq!(
        result.unwrap_err(),
        ActivityDomainError::InvalidSessionRange,
    );

    assert_eq!(session.started_at, session_started_at);

    assert_eq!(session.ended_at, Some(session_completed_at));

    assert_eq!(session.version, 3);
}
