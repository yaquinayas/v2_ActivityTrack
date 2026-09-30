use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    application::activity::activity_session_query_repository::{
        ActivityEventHistory, ActivitySegmentDetail, ActivitySessionDetail,
        ActivitySessionHistoryQuery, ActivitySessionSummary,
    },
    domain::activity::session_state::SessionState,
};

const DEFAULT_LIMIT: i64 = 20;
const MAX_LIMIT: i64 = 100;

#[derive(Debug, Deserialize)]
pub struct ActivitySessionHistoryParams {
    pub teacher_id: Option<Uuid>,
    pub state: Option<String>,
    pub academic_period_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
    pub teaching_context_id: Option<Uuid>,
    pub started_from: Option<DateTime<Utc>>,
    pub started_to: Option<DateTime<Utc>>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl ActivitySessionHistoryParams {
    pub fn into_query(
        self,
        authenticated_teacher_id: Option<Uuid>,
    ) -> Result<ActivitySessionHistoryQuery, String> {
        let limit = self.limit.unwrap_or(DEFAULT_LIMIT);
        let offset = self.offset.unwrap_or(0);

        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(format!("limit must be between 1 and {MAX_LIMIT}."));
        }
        if offset < 0 {
            return Err("offset must be greater than or equal to 0.".to_string());
        }
        if let (Some(started_from), Some(started_to)) = (self.started_from, self.started_to)
            && started_from > started_to
        {
            return Err("started_from must be before or equal to started_to.".to_string());
        }

        let state = self
            .state
            .map(|state| SessionState::try_from(state.as_str()).map_err(|error| error.to_string()))
            .transpose()?;

        Ok(ActivitySessionHistoryQuery {
            teacher_id: authenticated_teacher_id.or(self.teacher_id),
            academic_period_id: self.academic_period_id,
            course_id: self.course_id,
            group_id: self.group_id,
            teaching_context_id: self.teaching_context_id,
            state,
            started_from: self.started_from,
            started_to: self.started_to,
            limit,
            offset,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct ActivitySessionSummaryDto {
    pub id: Uuid,
    pub teacher_id: Uuid,
    pub teacher_email: Option<String>,
    pub teaching_context_id: Uuid,
    pub state: String,
    pub capture_mode: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub total_duration_seconds: Option<i64>,
    pub segment_count: i64,
}

#[derive(Debug, Serialize)]
pub struct ActivitySessionDetailDto {
    pub id: Uuid,
    pub teacher_id: Uuid,
    pub teacher_email: Option<String>,
    pub teaching_context_id: Uuid,
    pub period: ActivitySessionContextResourceDto,
    pub course: ActivitySessionContextResourceDto,
    pub group: ActivitySessionContextResourceDto,
    pub state: String,
    pub capture_mode: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub total_duration_seconds: Option<i64>,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub segments: Vec<ActivitySegmentDetailDto>,
    pub events: Vec<ActivityEventHistoryDto>,
}

#[derive(Debug, Serialize)]
pub struct ActivitySessionContextResourceDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct ActivitySegmentDetailDto {
    pub id: Uuid,
    pub activity_definition_id: Uuid,
    pub activity_name: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ActivityEventHistoryDto {
    pub id: Uuid,
    pub device_id: String,
    pub sequence_number: i64,
    pub event_type: String,
    pub occurred_at: DateTime<Utc>,
    pub payload: Value,
}

impl From<ActivitySessionSummary> for ActivitySessionSummaryDto {
    fn from(session: ActivitySessionSummary) -> Self {
        Self {
            id: session.id,
            teacher_id: session.teacher_id,
            teacher_email: session.teacher_email,
            teaching_context_id: session.teaching_context_id,
            state: session.state.to_string(),
            capture_mode: session.capture_mode.to_string(),
            started_at: session.started_at,
            ended_at: session.ended_at,
            total_duration_seconds: session.total_duration_seconds,
            segment_count: session.segment_count,
        }
    }
}

impl From<ActivitySessionDetail> for ActivitySessionDetailDto {
    fn from(session: ActivitySessionDetail) -> Self {
        Self {
            id: session.id,
            teacher_id: session.teacher_id,
            teacher_email: session.teacher_email,
            teaching_context_id: session.teaching_context_id,
            period: ActivitySessionContextResourceDto {
                id: session.period.id,
                code: session.period.code,
                name: session.period.name,
            },
            course: ActivitySessionContextResourceDto {
                id: session.course.id,
                code: session.course.code,
                name: session.course.name,
            },
            group: ActivitySessionContextResourceDto {
                id: session.group.id,
                code: session.group.code,
                name: session.group.name,
            },
            state: session.state.to_string(),
            capture_mode: session.capture_mode.to_string(),
            started_at: session.started_at,
            ended_at: session.ended_at,
            total_duration_seconds: session.total_duration_seconds,
            version: session.version,
            created_at: session.created_at,
            updated_at: session.updated_at,
            segments: session
                .segments
                .into_iter()
                .map(ActivitySegmentDetailDto::from)
                .collect(),
            events: session
                .events
                .into_iter()
                .map(ActivityEventHistoryDto::from)
                .collect(),
        }
    }
}

impl From<ActivitySegmentDetail> for ActivitySegmentDetailDto {
    fn from(segment: ActivitySegmentDetail) -> Self {
        Self {
            id: segment.id,
            activity_definition_id: segment.activity_definition_id,
            activity_name: segment.activity_name,
            started_at: segment.started_at,
            ended_at: segment.ended_at,
            notes: segment.notes,
        }
    }
}

impl From<ActivityEventHistory> for ActivityEventHistoryDto {
    fn from(event: ActivityEventHistory) -> Self {
        Self {
            id: event.id,
            device_id: event.device_id,
            sequence_number: event.sequence_number,
            event_type: event.event_type,
            occurred_at: event.occurred_at,
            payload: event.payload,
        }
    }
}
