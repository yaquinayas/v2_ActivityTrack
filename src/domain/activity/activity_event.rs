use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{capture_mode::CaptureMode, event_kind::ActivityEventKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityEvent {
    pub session_id: Uuid,
    pub metadata: ActivityEventMetadata,
    pub payload: ActivityEventPayload,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityEventMetadata {
    /// Identificador único del evento.
    pub id: Uuid,

    /// Dispositivo que generó el evento.
    pub device_id: String,

    /// Secuencia incremental generada por el dispositivo.
    pub sequence_number: i64,

    /// Momento en que ocurrió realmente el evento.
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivityEventPayload {
    SessionStarted {
        capture_mode: CaptureMode,
        teaching_context_id: Uuid,
    },

    SessionPaused,

    SessionResumed {
        segment_id: Uuid,
        activity_definition_id: Option<Uuid>,
    },

    SessionCompleted,

    SessionCancelled {
        reason: Option<String>,
    },

    ActivityStarted {
        segment_id: Uuid,
        activity_definition_id: Uuid,
    },

    ActivityEdited {
        segment_id: Uuid,
        activity_definition_id: Uuid,
        started_at: DateTime<Utc>,
        ended_at: DateTime<Utc>,
        notes: Option<String>,
    },

    ActivityDeleted {
        segment_id: Uuid,
    },

    SessionEdited {
        started_at: DateTime<Utc>,
        ended_at: DateTime<Utc>,
    },
}

impl ActivityEvent {
    pub fn kind(&self) -> ActivityEventKind {
        match &self.payload {
            ActivityEventPayload::SessionStarted { .. } => ActivityEventKind::SessionStarted,

            ActivityEventPayload::SessionPaused => ActivityEventKind::SessionPaused,

            ActivityEventPayload::SessionResumed { .. } => ActivityEventKind::SessionResumed,

            ActivityEventPayload::SessionCompleted => ActivityEventKind::SessionCompleted,

            ActivityEventPayload::SessionCancelled { .. } => ActivityEventKind::SessionCancelled,

            ActivityEventPayload::ActivityStarted { .. } => ActivityEventKind::ActivityStarted,

            ActivityEventPayload::ActivityEdited { .. } => ActivityEventKind::ActivityEdited,

            ActivityEventPayload::ActivityDeleted { .. } => ActivityEventKind::ActivityDeleted,

            ActivityEventPayload::SessionEdited { .. } => ActivityEventKind::SessionEdited,
        }
    }

    pub fn occurred_at(&self) -> DateTime<Utc> {
        self.metadata.occurred_at
    }
}
