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
        if self.state.is_closed() {

            return Err(ActivityDomainError::InvalidStateTransition);

        }

        self.state = SessionState::Started;

        self.touch(event.occurred_at());

        Ok(())
    }

    fn apply_session_paused(
        &mut self,
        _event: ActivityEvent,
    ) -> Result<(), ActivityDomainError> {
        self.state = self.state.pause()?;
        self.touch(event.occurred_at());
        Ok(())
    }

    fn apply_session_resumed(
        &mut self,
        _event: ActivityEvent,
        _activity_definition_id: Option<Uuid>,
    ) -> Result<(), ActivityDomainError> {
        self.state = self.state.resume()?;
        self.touch(event.occurred_at());
        Ok(())
    }

    fn apply_session_completed(
        &mut self,
        _event: ActivityEvent,
    ) -> Result<(), ActivityDomainError> {
        self.state = self.state.complete()?;
        self.ended_at = Some(event.occurred_at());
        self.recalculate_duration();
        Ok(())
    }

    fn apply_activity_started(
        &mut self,
        _event: ActivityEvent,
        _activity_definition_id: Uuid,
    ) -> Result<(), ActivityDomainError> {
        if !self.state.is_active() {
            return Err(ActivityDomainError::InvalidStateTransition);
        }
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
        //valdiar rango para que el segmento tenga duración positiva
        if started_at >= ended_at {
            return Err(ActivityDomainError::InvalidSegmentRange);
        }

        let existing = self
        .segments
        .iter_mut()
        .find(|s| s.id == segment_id);

        if (existing){
            existing.activity_definition_id = activity_definition_id;
            existing.started_at = started_at;
            existing.ended_at = ended_at;
            existing.notes = notes;
            existing.version += 1;
            existing.updated_at = event.occurred_at();

        }else{
           let segment = ActivitySegment {
                id: segment_id,
                activity_definition_id,
                started_at,
                ended_at,
                notes,
                version: 1,
                created_at: event.occurred_at(),
                updated_at: event.occurred_at(),
            }; 
            self.segments.push(segment);
        }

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


    //helpers
    //1.1
    fn active_segment_mut(&mut self) -> Option<&mut ActivitySegment> {
        self.segments
            .iter_mut()
            .find(|segment| segment.is_open())
    }
        //1.2versión de solo lectura
    fn active_segment(&self) -> Option<&ActivitySegment> {
        self.segments
            .iter()
            .find(|segment| segment.is_open())
    }
    //2actualizar la sesión
    fn touch(
        &mut self,
        timestamp: DateTime<Utc>,
    ) {
        self.updated_at = timestamp;
    }
    //3para agregar, editar, eliminar se aumenta versión
    fn increment_version(&mut self){
        self.version += 1;
    }
        //4Devuelve Option<i64> con el Some
    fn recalculate_duration(&mut self) {
        self.total_duration_seconds = Some(
            self.segments
                .iter()
                .filter_map(ActivitySegment::duration_seconds)
                .sum(),
        );
    }

        //5Una de las reglas principales del dominio
    fn validate_segment_overlaps(
        &self,
    ) -> Result<(), ActivityDomainError> {

        for (i, current) in self.segments.iter().enumerate() {
            for other in self.segments.iter().skip(i + 1) {

                if current.overlaps(other) {
                    return Err(ActivityDomainError::SegmentOverlap);
                }
            }
        }

        Ok(())
    }
    //1,2,4,5 se llaman despues de crear, editar, reabrir un segmento para mantener invariante el agregado

    //end helpers
}