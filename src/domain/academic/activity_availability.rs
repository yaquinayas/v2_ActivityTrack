use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityAvailability {
    pub id: Uuid,
    pub activity_id: Uuid,
    pub academic_period_id: Uuid,
    pub group_id: Uuid,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
