use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{
    activity_event::{ActivityEvent, ActivityEventPayload},
    activity_segment::ActivitySegment,
    capture_mode::CaptureMode,
    errors::ActivityDomainError,
    session_state::SessionState,
};

#[derive(Debug, Clone)]
pub struct ActivitySession {
    pub id: Uuid,

    pub teacher_id: Uuid,

    pub teaching_context_id: Uuid,

    pub state: SessionState,

    pub capture_mode: CaptureMode,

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
        teaching_context_id: Uuid,
        ocurred_at: DateTime<Utc>,
        capture_mode: CaptureMode,
    ) -> Self {
        Self {
            id,
            teacher_id,
            teaching_context_id,
            state: SessionState::Started,
            capture_mode,
            started_at: DateTime::<Utc>::MIN_UTC,
            ended_at: None,
            total_duration_seconds: None,
            version: 0,
            created_at: DateTime::<Utc>::MIN_UTC,
            updated_at: DateTime::<Utc>::MIN_UTC,
            segments: Vec::new(),
        }
    }

    pub fn apply(&mut self, event: ActivityEvent) -> Result<(), ActivityDomainError> {
        let occurred_at = event.occurred_at();
        let payload = event.payload;

        match payload {
            ActivityEventPayload::SessionStarted {
                teaching_context_id,
                ..
            } => self.apply_session_started(occurred_at, teaching_context_id),

            ActivityEventPayload::SessionPaused => self.apply_session_paused(occurred_at),

            ActivityEventPayload::SessionResumed {
                segment_id,
                activity_definition_id,
            } => self.apply_session_resumed(occurred_at, Some(segment_id), activity_definition_id),

            ActivityEventPayload::SessionCompleted => self.apply_session_completed(occurred_at),

            ActivityEventPayload::SessionCancelled { .. } => {
                self.apply_session_cancelled(occurred_at)
            }

            ActivityEventPayload::ActivityStarted {
                segment_id,
                activity_definition_id,
            } => self.apply_activity_started(occurred_at, segment_id, activity_definition_id),

            ActivityEventPayload::ActivityEdited {
                segment_id,
                activity_definition_id,
                started_at,
                ended_at,
                notes,
            } => self.apply_activity_edited(
                occurred_at,
                segment_id,
                activity_definition_id,
                started_at,
                ended_at,
                notes,
            ),

            ActivityEventPayload::ActivityDeleted { segment_id } => {
                self.apply_activity_deleted(occurred_at, segment_id)
            }

            ActivityEventPayload::SessionEdited {
                started_at,
                ended_at,
            } => self.apply_session_edited(occurred_at, started_at, ended_at),
        }
    }
    //para validar la transición y actualizar el agregado.

    fn apply_session_started(
        &mut self,
        occurred_at: DateTime<Utc>,
        teaching_context_id: Uuid,
    ) -> Result<(), ActivityDomainError> {
        if self.version > 0 || self.teaching_context_id != teaching_context_id {
            return Err(ActivityDomainError::InvalidStateTransition);
        }

        self.state = SessionState::Started;

        self.started_at = occurred_at;

        self.created_at = occurred_at;

        self.updated_at = occurred_at;
        //el primer evento inicializa el agregado
        self.version = 1;

        Ok(())
    }

    fn apply_session_paused(
        &mut self,
        occurred_at: DateTime<Utc>,
    ) -> Result<(), ActivityDomainError> {
        if let Some(segment) = self.active_segment_mut() {
            segment.close(occurred_at)?;
        }

        self.state = self.state.pause()?;
        self.recalculate_duration();
        self.increment_version();
        self.touch(occurred_at);

        Ok(())
    }

    fn apply_session_resumed(
        &mut self,
        occurred_at: DateTime<Utc>,
        segment_id: Option<Uuid>,
        activity_definition_id: Option<Uuid>,
    ) -> Result<(), ActivityDomainError> {
        self.state = self.state.resume()?;

        let activity_definition_id = match activity_definition_id {
            Some(activity_definition_id) => activity_definition_id,

            None => self
                .segments
                .last()
                .map(|segment| segment.activity_definition_id)
                .ok_or(ActivityDomainError::NoPreviousActivity)?,
        };

        self.segments.push(ActivitySegment::new(
            segment_id.expect("reason"),
            activity_definition_id,
            occurred_at,
        ));

        self.validate_segment_overlaps()?;

        self.increment_version();

        self.touch(occurred_at);

        Ok(())
    }

    fn apply_session_completed(
        &mut self,

        occurred_at: DateTime<Utc>,
    ) -> Result<(), ActivityDomainError> {
        if let Some(segment) = self.active_segment_mut() {
            segment.close(occurred_at)?;
        }

        self.state = self.state.complete()?;

        self.ended_at = Some(occurred_at);

        self.recalculate_duration();

        self.increment_version();

        self.touch(occurred_at);

        Ok(())
    }

    fn apply_session_cancelled(
        &mut self,
        occurred_at: DateTime<Utc>,
    ) -> Result<(), ActivityDomainError> {
        if let Some(segment) = self.active_segment_mut() {
            segment.close(occurred_at)?;
        }
        self.state = self.state.cancel()?;
        self.ended_at = Some(occurred_at);
        self.recalculate_duration();
        self.increment_version();
        self.touch(occurred_at);
        Ok(())
    }
    //activity_segment: Sino existe segmento activo
    //-> crear segmento. Si existe segmento activo
    //-> crear segmento actual
    //-> crear nuevo segmento

    //esta es la firma del método
    fn apply_activity_started(
        &mut self,
        occurred_at: DateTime<Utc>,
        segment_id: Uuid,
        activity_definition_id: Uuid,
    ) -> Result<(), ActivityDomainError> {
        if !self.state.is_active() {
            return Err(ActivityDomainError::InvalidStateTransition);
        }

        if let Some(segment) = self.active_segment_mut() {
            segment.close(occurred_at)?;
        }

        self.segments.push(ActivitySegment::new(
            segment_id,
            activity_definition_id,
            occurred_at,
        ));

        self.validate_segment_overlaps()?;

        self.increment_version();
        self.touch(occurred_at);

        Ok(())
    }

    fn apply_activity_edited(
        &mut self,
        occurred_at: DateTime<Utc>,
        segment_id: Uuid,
        activity_definition_id: Uuid,
        started_at: DateTime<Utc>,
        ended_at: DateTime<Utc>,
        notes: Option<String>,
    ) -> Result<(), ActivityDomainError> {
        //valdiar rango para que el segmento tenga duración positiva
        if started_at >= ended_at {
            return Err(ActivityDomainError::InvalidSegmentRange);
        }
        let candidate = ActivitySegment {
            id: segment_id,
            activity_definition_id,
            started_at,
            ended_at: Some(ended_at),
            notes: notes.clone(),
            version: 1,
            created_at: occurred_at,
            updated_at: occurred_at,
        };

        for segment in &self.segments {
            if segment.id == segment_id {
                continue;
            }

            if segment.overlaps(&candidate) {
                return Err(ActivityDomainError::SegmentOverlap);
            }
        }

        if let Some(segment) = self
            .segments
            .iter_mut()
            .find(|segment| segment.id == segment_id)
        {
            segment.edit(
                activity_definition_id,
                started_at,
                ended_at,
                notes,
                occurred_at,
            )?;
        } else {
            self.segments.push(candidate);
        }

        self.recalculate_duration();

        self.increment_version();

        self.touch(occurred_at);

        Ok(())
    }

    fn apply_activity_deleted(
        &mut self,
        occurred_at: DateTime<Utc>,
        segment_id: Uuid,
    ) -> Result<(), ActivityDomainError> {
        let index = self
            .segments
            .iter()
            .position(|segment| segment.id == segment_id)
            .ok_or(ActivityDomainError::SegmentNotFound)?;

        self.segments.remove(index);

        self.recalculate_duration();

        self.increment_version();

        self.touch(occurred_at);
        Ok(())
    }

    fn apply_session_edited(
        &mut self,
        occurred_at: DateTime<Utc>,
        started_at: DateTime<Utc>,
        ended_at: DateTime<Utc>,
    ) -> Result<(), ActivityDomainError> {
        self.validate_session_range(started_at, ended_at)?;

        self.started_at = started_at;
        self.ended_at = Some(ended_at);

        self.recalculate_duration();

        self.increment_version();

        self.touch(occurred_at);

        Ok(())
    }

    pub fn rehydrate(
        id: Uuid,
        teacher_id: Uuid,
        teaching_context_id: Uuid,
        state: SessionState,
        capture_mode: CaptureMode,
        started_at: DateTime<Utc>,
        ended_at: Option<DateTime<Utc>>,
        total_duration_seconds: Option<i64>,
        version: i32,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
        segments: Vec<ActivitySegment>,
    ) -> Self {
        Self {
            id,
            teacher_id,
            teaching_context_id,
            state,
            capture_mode,
            started_at,
            ended_at,
            total_duration_seconds,
            version,
            created_at,
            updated_at,
            segments,
        }
    }

    //helpers
    //1.1
    fn active_segment_mut(&mut self) -> Option<&mut ActivitySegment> {
        self.segments.iter_mut().find(|segment| segment.is_open())
    }
    //1.2versión de solo lectura
    fn active_segment(&self) -> Option<&ActivitySegment> {
        self.segments.iter().find(|segment| segment.is_open())
    }
    //2actualizar la sesión
    fn touch(&mut self, timestamp: DateTime<Utc>) {
        self.updated_at = timestamp;
    }
    //3para agregar, editar, eliminar se aumenta versión
    fn increment_version(&mut self) {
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
    fn validate_segment_overlaps(&self) -> Result<(), ActivityDomainError> {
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

    //Todos los segmentos deben quedar al interior de la sesión
    fn validate_session_range(
        &self,
        started_at: DateTime<Utc>,
        ended_at: DateTime<Utc>,
    ) -> Result<(), ActivityDomainError> {
        if started_at >= ended_at {
            return Err(ActivityDomainError::InvalidSessionRange);
        }

        for segment in &self.segments {
            if segment.started_at < started_at {
                return Err(ActivityDomainError::InvalidSessionRange);
            }

            let segment_ended_at = segment
                .ended_at
                .ok_or(ActivityDomainError::InvalidSessionRange)?;

            if segment_ended_at > ended_at {
                return Err(ActivityDomainError::InvalidSessionRange);
            }
        }

        Ok(())
    }

    //end helpers
}
