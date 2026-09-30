use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

use crate::domain::activity::capture_mode::CaptureMode;
use crate::domain::activity::{repository_error::RepositoryError, session_state::SessionState};

pub struct ActivitySessionHistoryQuery {
    pub teacher_id: Option<Uuid>,
    pub academic_period_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
    pub teaching_context_id: Option<Uuid>,
    pub state: Option<SessionState>,
    pub started_from: Option<DateTime<Utc>>,
    pub started_to: Option<DateTime<Utc>>,
    pub limit: i64,
    pub offset: i64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ActivitySessionSummary {
    pub id: Uuid,
    pub teacher_id: Uuid,
    pub teacher_email: Option<String>,
    pub teaching_context_id: Uuid,
    pub state: SessionState,
    pub capture_mode: CaptureMode,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub total_duration_seconds: Option<i64>,
    pub segment_count: i64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ActivitySessionDetail {
    pub id: Uuid,
    pub teacher_id: Uuid,
    pub teacher_email: Option<String>,
    pub teaching_context_id: Uuid,
    pub period: ActivitySessionContextResource,
    pub course: ActivitySessionContextResource,
    pub group: ActivitySessionContextResource,
    pub state: SessionState,
    pub capture_mode: CaptureMode,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub total_duration_seconds: Option<i64>,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub segments: Vec<ActivitySegmentDetail>,
    pub events: Vec<ActivityEventHistory>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ActivitySessionContextResource {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ActivitySegmentDetail {
    pub id: Uuid,
    pub activity_definition_id: Uuid,
    pub activity_name: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ActivityEventHistory {
    pub id: Uuid,
    pub device_id: String,
    pub sequence_number: i64,
    pub event_type: String,
    pub occurred_at: DateTime<Utc>,
    pub payload: Value,
}

#[async_trait]
pub trait ActivitySessionQueryRepository {
    async fn list(
        &self,
        query: &ActivitySessionHistoryQuery,
    ) -> Result<Vec<ActivitySessionSummary>, RepositoryError>;

    async fn find_active_by_teacher(
        &self,
        teacher_id: Uuid,
    ) -> Result<Option<ActivitySessionSummary>, RepositoryError>;

    async fn find_detail(
        &self,
        session_id: Uuid,
    ) -> Result<Option<ActivitySessionDetail>, RepositoryError>;
}
