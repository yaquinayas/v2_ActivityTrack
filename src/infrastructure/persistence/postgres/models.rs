use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

/// ===============================
/// activity_sessions
/// ===============================
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ActivitySessionRow {
    pub id: Uuid,
    pub teacher_id: Uuid,
    pub teaching_context_id: Uuid,
    pub state: String,
    pub capture_mode: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub total_duration_seconds: Option<i64>,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// ===============================
/// activity_segments
/// ===============================
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ActivitySegmentRow {
    pub id: Uuid,
    pub session_id: Uuid,
    pub activity_definition_id: Uuid,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// ===============================
/// activity_events
/// ===============================
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ActivityEventRow {
    pub id: Uuid,
    pub session_id: Uuid,
    pub device_id: String,
    pub sequence_number: i64,
    pub event_type: String,
    pub occurred_at: DateTime<Utc>,
    pub payload_json: Value,
    pub metadata_json: Value,
    pub created_at: DateTime<Utc>,
}
