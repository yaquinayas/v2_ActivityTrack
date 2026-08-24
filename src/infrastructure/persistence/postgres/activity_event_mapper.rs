use chrono::Utc;
use serde_json::{Value, json};

use crate::{
    domain::activity::{
        activity_event::{ActivityEvent, ActivityEventPayload},
        event_kind::ActivityEventKind,
    },
    infrastructure::persistence::postgres::models::ActivityEventRow,
};
pub fn event_to_row(event: &ActivityEvent) -> ActivityEventRow {
    ActivityEventRow {
        id: event.metadata.id,
        session_id: event.session_id,
        device_id: event.metadata.device_id.clone(),
        sequence_number: event.metadata.sequence_number,
        event_type: event_kind_to_string(event.kind()),
        occurred_at: event.metadata.occurred_at,
        payload_json: payload_to_json(&event.payload),
        metadata_json: json!({}),
        created_at: Utc::now(),
    }
}

fn payload_to_json(payload: &ActivityEventPayload) -> Value {
    match payload {
        ActivityEventPayload::SessionStarted {
            capture_mode,
            teaching_context_id,
        } => {
            json!({
                "capture_mode": capture_mode.to_string(),
                "teaching_context_id": teaching_context_id
            })
        }

        ActivityEventPayload::SessionPaused => {
            json!({})
        }

        ActivityEventPayload::SessionResumed {
            segment_id,
            activity_definition_id,
        } => {
            json!({
                "segment_id": segment_id,
                "activity_definition_id": activity_definition_id,
            })
        }

        ActivityEventPayload::SessionCompleted => {
            json!({})
        }

        ActivityEventPayload::SessionCancelled { reason } => {
            json!({ "reason": reason })
        }

        ActivityEventPayload::ActivityStarted {
            segment_id,
            activity_definition_id,
        } => {
            json!({
                "segment_id": segment_id,
                "activity_definition_id": activity_definition_id,
            })
        }

        ActivityEventPayload::ActivityEdited {
            segment_id,
            activity_definition_id,
            started_at,
            ended_at,
            notes,
        } => {
            json!({
                "segment_id": segment_id,
                "activity_definition_id": activity_definition_id,
                "started_at": started_at,
                "ended_at": ended_at,
                "notes": notes,
            })
        }

        ActivityEventPayload::ActivityDeleted { segment_id } => {
            json!({
                "segment_id": segment_id,
            })
        }

        ActivityEventPayload::SessionEdited {
            started_at,
            ended_at,
        } => {
            json!({
                "started_at": started_at,
                "ended_at": ended_at,
            })
        }
    }
}

fn event_kind_to_string(kind: ActivityEventKind) -> String {
    match kind {
        ActivityEventKind::SessionStarted => "SessionStarted".to_string(),

        ActivityEventKind::SessionPaused => "SessionPaused".to_string(),

        ActivityEventKind::SessionResumed => "SessionResumed".to_string(),

        ActivityEventKind::SessionCompleted => "SessionCompleted".to_string(),

        ActivityEventKind::SessionCancelled => "SessionCancelled".to_string(),

        ActivityEventKind::ActivitySelected => "ActivitySelected".to_string(),

        ActivityEventKind::ActivityEdited => "ActivityEdited".to_string(),

        ActivityEventKind::ActivityDeleted => "ActivityDeleted".to_string(),

        ActivityEventKind::ActivityStarted => "ActivityStarted".to_string(),

        ActivityEventKind::SessionEdited => "SessionEdited".to_string(),
    }
}
