use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    application::activity::{
        process_activity_events_request::ProcessActivityEventsRequest,
        process_activity_events_response::{ProcessActivityEventsResponse, RejectedActivityEvent},
    },
    domain::activity::activity_event::{
        ActivityEvent, ActivityEventMetadata, ActivityEventPayload,
    },
    domain::activity::capture_mode::CaptureMode,
};

#[derive(Debug, Deserialize)]
pub struct ProcessActivityEventsRequestDto {
    pub events: Vec<ActivityEventDto>,
}

#[derive(Debug, Deserialize)]
pub struct ActivityEventDto {
    pub event_id: Uuid,
    pub session_id: Uuid,
    pub device_id: String,
    pub sequence_number: i64,
    pub occurred_at: DateTime<Utc>,

    #[serde(flatten)]
    pub payload: ActivityEventPayloadDto,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "event_type")]
pub enum ActivityEventPayloadDto {
    SessionStarted {
        #[serde(default)]
        capture_mode: CaptureModeDto,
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

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CaptureModeDto {
    #[default]
    Live,
    Retrospective,
}

#[derive(Debug, Serialize)]
pub struct ProcessActivityEventsResponseDto {
    pub accepted: Vec<Uuid>,
    pub ignored: Vec<Uuid>,
    pub rejected: Vec<RejectedActivityEventDto>,
}

#[derive(Debug, Serialize)]
pub struct RejectedActivityEventDto {
    pub event_id: Uuid,
    pub reason: String,
}

impl ProcessActivityEventsRequestDto {
    pub fn into_request(self, teacher_id: Uuid) -> ProcessActivityEventsRequest {
        ProcessActivityEventsRequest {
            teacher_id,
            events: self.events.into_iter().map(ActivityEvent::from).collect(),
        }
    }
}

impl From<ActivityEventDto> for ActivityEvent {
    fn from(dto: ActivityEventDto) -> Self {
        Self {
            session_id: dto.session_id,
            metadata: ActivityEventMetadata {
                id: dto.event_id,
                device_id: dto.device_id,
                sequence_number: dto.sequence_number,
                occurred_at: dto.occurred_at,
            },
            payload: dto.payload.into(),
        }
    }
}

impl From<ActivityEventPayloadDto> for ActivityEventPayload {
    fn from(dto: ActivityEventPayloadDto) -> Self {
        match dto {
            ActivityEventPayloadDto::SessionStarted {
                capture_mode,
                teaching_context_id,
            } => Self::SessionStarted {
                capture_mode: match capture_mode {
                    CaptureModeDto::Live => CaptureMode::Live,
                    CaptureModeDto::Retrospective => CaptureMode::Retrospective,
                },
                teaching_context_id,
            },
            ActivityEventPayloadDto::SessionPaused => Self::SessionPaused,
            ActivityEventPayloadDto::SessionResumed {
                segment_id,
                activity_definition_id,
            } => Self::SessionResumed {
                segment_id,
                activity_definition_id,
            },
            ActivityEventPayloadDto::SessionCompleted => Self::SessionCompleted,
            ActivityEventPayloadDto::SessionCancelled { reason } => {
                Self::SessionCancelled { reason }
            }
            ActivityEventPayloadDto::ActivityStarted {
                segment_id,
                activity_definition_id,
            } => Self::ActivityStarted {
                segment_id,
                activity_definition_id,
            },
            ActivityEventPayloadDto::ActivityEdited {
                segment_id,
                activity_definition_id,
                started_at,
                ended_at,
                notes,
            } => Self::ActivityEdited {
                segment_id,
                activity_definition_id,
                started_at,
                ended_at,
                notes,
            },
            ActivityEventPayloadDto::ActivityDeleted { segment_id } => {
                Self::ActivityDeleted { segment_id }
            }
            ActivityEventPayloadDto::SessionEdited {
                started_at,
                ended_at,
            } => Self::SessionEdited {
                started_at,
                ended_at,
            },
        }
    }
}

impl From<ProcessActivityEventsResponse> for ProcessActivityEventsResponseDto {
    fn from(response: ProcessActivityEventsResponse) -> Self {
        Self {
            accepted: response.accepted,
            ignored: response.ignored,
            rejected: response
                .rejected
                .into_iter()
                .map(RejectedActivityEventDto::from)
                .collect(),
        }
    }
}

impl From<RejectedActivityEvent> for RejectedActivityEventDto {
    fn from(event: RejectedActivityEvent) -> Self {
        Self {
            event_id: event.event_id,
            reason: event.reason,
        }
    }
}
