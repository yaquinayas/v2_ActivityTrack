use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeachingContext {
    pub id: Uuid,
    pub teacher_id: Uuid,
    pub teacher_email: Option<String>,
    pub academic_period_id: Uuid,
    pub group_id: Uuid,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
