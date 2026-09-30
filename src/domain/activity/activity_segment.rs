use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::errors::ActivityDomainError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivitySegment {
    pub id: Uuid,

    /// Actividad realizada durante este segmento.
    pub activity_definition_id: Uuid,

    /// Inicio del segmento.
    pub started_at: DateTime<Utc>,

    /// Fin del segmento.
    /// None indica que el segmento continua abierto
    pub ended_at: Option<DateTime<Utc>>,

    /// Observaciones opcionales.
    pub notes: Option<String>,

    /// Versión del segmento.
    pub version: i32,

    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ActivitySegment {

    pub fn new(
        id: Uuid,
        activity_definition_id: Uuid,
        started_at: DateTime<Utc>
    ) -> Self{
        Self {
            id,
            activity_definition_id,
            started_at,
            ended_at: None,
            notes: None,
            version: 1,
            created_at: started_at,
            updated_at: started_at,
        }
    }
    
    pub fn close(
        &mut self,
        ended_at: DateTime<Utc>,
    ) -> Result <(), ActivityDomainError> {
        //si se quiere segmentos de 0 segundos se quita el = del if siguiente
        if ended_at <= self.started_at {
            return Err(ActivityDomainError::InvalidSegmentRange)
        }

        self.ended_at = Some(ended_at);
        self.updated_at = ended_at;

        Ok(())
    }

    pub fn edit (
        &mut self,
        activity_definition_id: Uuid,
        started_at: DateTime<Utc>,
        ended_at: DateTime<Utc>,
        notes: Option<String>,
        updated_at: DateTime<Utc>,
    ) -> Result <(), ActivityDomainError> {
        if started_at >=ended_at {
            return Err(ActivityDomainError::InvalidSegmentRange);
        }

        self.activity_definition_id = activity_definition_id;
        self.started_at = started_at;
        self.ended_at = Some(ended_at);
        self.notes = notes;
        self.version += 1;
        self.updated_at = updated_at;

        Ok(())
    }

    pub fn is_open(&self) -> bool {
        self.ended_at.is_none()
    }

    pub fn duration_seconds(&self) -> Option<i64> {
        self.ended_at
            .map(|ended_at| (ended_at - self.started_at).num_seconds())
    }

    pub fn overlaps(&self, other: &ActivitySegment) -> bool {
        let self_end = self.ended_at.unwrap_or(DateTime::<Utc>::MAX_UTC);
        let other_end = other.ended_at.unwrap_or(DateTime::<Utc>::MAX_UTC);

        self.started_at < other_end 
            && self_end > other.started_at
    }
/*mapper necesita una sesión existente
permite que un agregado persistido vuelva a existir en memoria

no se llama a edit o new. Solo se reconstruye el objeto
*/
    pub fn rehydrate(
        id: Uuid,
        activity_definition_id: Uuid,
        started_at: DateTime<Utc>,
        ended_at: Option<DateTime<Utc>>,
        notes: Option<String>,
        version: i32,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {

        Self {
            id,
            activity_definition_id,
            started_at,
            ended_at,
            notes,
            version,
            created_at,
            updated_at,
        }
    }
}
