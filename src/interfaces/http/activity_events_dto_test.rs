use chrono::{TimeZone, Utc};
use serde_json::json;
use uuid::Uuid;

use crate::{
    application::activity::process_activity_events_request::ProcessActivityEventsRequest,
    domain::activity::activity_event::ActivityEventPayload,
    interfaces::http::activity_events_dto::ProcessActivityEventsRequestDto,
};

#[test]
fn request_dto_deserializes_and_maps_to_domain() {
    let teacher_id = Uuid::new_v4();
    let event_id = Uuid::new_v4();
    let session_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();
    let activity_definition_id = Uuid::new_v4();
    let occurred_at = Utc.with_ymd_and_hms(2026, 8, 12, 14, 0, 0).unwrap();

    let value = json!({
        "teacher_id": teacher_id,
        "events": [{
            "event_id": event_id,
            "session_id": session_id,
            "device_id": "device-1",
            "sequence_number": 7,
            "occurred_at": occurred_at,
            "event_type": "ActivityStarted",
            "segment_id": segment_id,
            "activity_definition_id": activity_definition_id
        }]
    });

    let dto: ProcessActivityEventsRequestDto = serde_json::from_value(value).unwrap();
    let request = ProcessActivityEventsRequest::from(dto);
    let event = &request.events[0];

    assert_eq!(request.teacher_id, teacher_id);
    assert_eq!(event.metadata.id, event_id);
    assert_eq!(event.session_id, session_id);
    assert_eq!(event.metadata.device_id, "device-1");
    assert_eq!(event.metadata.sequence_number, 7);
    assert_eq!(event.metadata.occurred_at, occurred_at);
    assert_eq!(
        event.payload,
        ActivityEventPayload::ActivityStarted {
            segment_id,
            activity_definition_id,
        }
    );
}

#[test]
fn request_dto_rejects_unknown_event_type() {
    let value = json!({
        "teacher_id": Uuid::new_v4(),
        "events": [{
            "event_id": Uuid::new_v4(),
            "session_id": Uuid::new_v4(),
            "device_id": "device-1",
            "sequence_number": 1,
            "occurred_at": "2026-08-12T14:00:00Z",
            "event_type": "UnknownEvent"
        }]
    });

    let result = serde_json::from_value::<ProcessActivityEventsRequestDto>(value);

    assert!(result.is_err());
}
