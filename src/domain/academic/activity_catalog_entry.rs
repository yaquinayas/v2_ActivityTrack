use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityCatalogEntry {
    pub id: Uuid,
    pub activity_id: Uuid,
    pub model_id: Uuid,
    pub category_id: Uuid,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
