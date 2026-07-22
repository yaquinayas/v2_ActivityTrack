use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{
    activity_event::{
        ActivityEvent,
        ActivityEventPayload,
    },
    activity_segment::ActivitySegment,
    errors::ActivityDomainError,
    session_state::SessionState,
};

#[derive(Debug, Clone)]
pub struct ActivitySession {
    pub id: Uuid,

    pub teacher_id: Uuid,

    pub state: SessionState,

    pub started_at: DateTime<Utc>,

    pub ended_at: Option<DateTime<Utc>>,

    pub total_duration_seconds: Option<i64>,

    pub version: i32,

    pub created_at: DateTime<Utc>,

    pub updated_at: DateTime<Utc>,

    pub segments: Vec<ActivitySegment>,
}

impl ActivitySession {
    pub fn new(
        id: Uuid,
        teacher_id: Uuid,
        started_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            teacher_id,
            state: SessionState::Started,
            started_at,
            ended_at: None,
            total_duration_seconds: None,
            version: 1,
            created_at: started_at,
            updated_at: started_at,
            segments: Vec::new(),
        }
    }

    pub fn apply(
        &mut self,
        event: ActivityEvent,
    ) -> Result<(), ActivityDomainError> {
        match event.payload {
            ActivityEventPayload::SessionStarted => {
                self.apply_session_started(event)
            }

            ActivityEventPayload::SessionPaused => {
                self.apply_session_paused(event)
            }

            ActivityEventPayload::SessionResumed {
                activity_definition_id,
            } => {
                self.apply_session_resumed(
                    event,
                    activity_definition_id,
                )
            }

            ActivityEventPayload::SessionCompleted => {
                self.apply_session_completed(event)
            }

            ActivityEventPayload::ActivityStarted {
                activity_definition_id,
            } => {
                self.apply_activity_started(
                    event,
                    activity_definition_id,
                )
            }

            ActivityEventPayload::ActivityEdited {
                segment_id,
                activity_definition_id,
                started_at,
                ended_at,
                notes,
            } => {
                self.apply_activity_edited(
                    event,
                    segment_id,
                    activity_definition_id,
                    started_at,
                    ended_at,
                    notes,
                )
            }

            ActivityEventPayload::ActivityDeleted {
                segment_id,
            } => {
                self.apply_activity_deleted(
                    event,
                    segment_id,
                )
            }

            ActivityEventPayload::SessionEdited {
                started_at,
                ended_at,
            } => {
                self.apply_session_edited(
                    event,
                    started_at,
                    ended_at,
                )
            }
        }
    }

    fn apply_session_started(
        &mut self,
        _event: ActivityEvent,
    ) -> Result<(), ActivityDomainError> {
        Ok(())
    }

    fn apply_session_paused(
        &mut self,
        _event: ActivityEvent,
    ) -> Result<(), ActivityDomainError> {
        Ok(())
    }

    fn apply_session_resumed(
        &mut self,
        _event: ActivityEvent,
        _activity_definition_id: Option<Uuid>,
    ) -> Result<(), ActivityDomainError> {
        Ok(())
    }

    fn apply_session_completed(
        &mut self,
        _event: ActivityEvent,
    ) -> Result<(), ActivityDomainError> {
        Ok(())
    }

    fn apply_activity_started(
        &mut self,
        _event: ActivityEvent,
        _activity_definition_id: Uuid,
    ) -> Result<(), ActivityDomainError> {
        Ok(())
    }

    fn apply_activity_edited(
        &mut self,
        _event: ActivityEvent,
        _segment_id: Uuid,
        _activity_definition_id: Uuid,
        _started_at: DateTime<Utc>,
        _ended_at: DateTime<Utc>,
        _notes: Option<String>,
    ) -> Result<(), ActivityDomainError> {
        Ok(())
    }

    fn apply_activity_deleted(
        &mut self,
        _event: ActivityEvent,
        _segment_id: Uuid,
    ) -> Result<(), ActivityDomainError> {
        Ok(())
    }

    fn apply_session_edited(
        &mut self,
        _event: ActivityEvent,
        _started_at: DateTime<Utc>,
        _ended_at: DateTime<Utc>,
    ) -> Result<(), ActivityDomainError> {
        Ok(())
    }
}