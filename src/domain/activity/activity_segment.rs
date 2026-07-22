use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivitySegment {
    pub id: Uuid,

    /// Actividad realizada durante este segmento.
    pub activity_definition_id: Uuid,

    /// Inicio del segmento.
    pub started_at: DateTime<Utc>,

    /// Fin del segmento.
    pub ended_at: DateTime<Utc>,

    /// Observaciones opcionales.
    pub notes: Option<String>,

    /// Versión del segmento.
    pub version: i32,

    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ActivitySegment {
    pub fn duration_seconds(&self) -> i64 {
        (self.ended_at - self.started_at).num_seconds()
    }

    pub fn overlaps(&self, other: &ActivitySegment) -> bool {
        self.started_at < other.ended_at && self.ended_at > other.started_at
    }
}