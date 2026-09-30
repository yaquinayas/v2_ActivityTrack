use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::activity::activity_session_query_repository::{
        ActivityEventHistory, ActivitySegmentDetail, ActivitySessionDetail,
        ActivitySessionHistoryQuery, ActivitySessionQueryRepository, ActivitySessionSummary,
    },
    domain::activity::{
        capture_mode::CaptureMode, repository_error::RepositoryError, session_state::SessionState,
    },
};

#[derive(sqlx::FromRow)]
struct SessionSummaryRow {
    id: Uuid,
    teacher_id: Uuid,
    teacher_email: Option<String>,
    teaching_context_id: Uuid,
    state: String,
    capture_mode: String,
    started_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
    total_duration_seconds: Option<i64>,
    segment_count: i64,
}

#[derive(sqlx::FromRow)]
struct SessionDetailRow {
    id: Uuid,
    teacher_id: Uuid,
    teacher_email: Option<String>,
    teaching_context_id: Uuid,
    period_id: Uuid,
    period_code: String,
    period_name: String,
    course_id: Uuid,
    course_code: String,
    course_name: String,
    group_id: Uuid,
    group_code: String,
    group_name: String,
    state: String,
    capture_mode: String,
    started_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
    total_duration_seconds: Option<i64>,
    version: i32,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(sqlx::FromRow)]
struct SegmentDetailRow {
    id: Uuid,
    activity_definition_id: Uuid,
    activity_name: String,
    started_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
    notes: Option<String>,
}

#[derive(sqlx::FromRow)]
struct EventHistoryRow {
    id: Uuid,
    device_id: String,
    sequence_number: i64,
    event_type: String,
    occurred_at: DateTime<Utc>,
    payload_json: Value,
}

pub struct SqlxActivitySessionQueryRepository {
    pool: PgPool,
}

impl SqlxActivitySessionQueryRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn parse_state(state: &str) -> Result<SessionState, RepositoryError> {
    if state == "Active" {
        return Ok(SessionState::Started);
    }

    SessionState::try_from(state).map_err(|error| RepositoryError::MappingError(error.to_string()))
}

fn summary_from_row(row: SessionSummaryRow) -> Result<ActivitySessionSummary, RepositoryError> {
    Ok(ActivitySessionSummary {
        id: row.id,
        teacher_id: row.teacher_id,
        teacher_email: row.teacher_email,
        teaching_context_id: row.teaching_context_id,
        state: parse_state(&row.state)?,
        capture_mode: CaptureMode::try_from(row.capture_mode.as_str())
            .map_err(|error| RepositoryError::MappingError(error.to_string()))?,
        started_at: row.started_at,
        ended_at: row.ended_at,
        total_duration_seconds: row.total_duration_seconds,
        segment_count: row.segment_count,
    })
}

#[async_trait]
impl ActivitySessionQueryRepository for SqlxActivitySessionQueryRepository {
    async fn list(
        &self,
        query: &ActivitySessionHistoryQuery,
    ) -> Result<Vec<ActivitySessionSummary>, RepositoryError> {
        let state = query.state.map(|state| state.to_string());
        let rows = sqlx::query_as::<_, SessionSummaryRow>(
            r#"
            SELECT
                session.id,
                session.teacher_id,
                teacher.email AS teacher_email,
                session.teaching_context_id,
                session.state,
                session.capture_mode,
                session.started_at,
                session.ended_at,
                session.total_duration_seconds,
                COUNT(segment.id) AS segment_count
            FROM activity_sessions AS session
            LEFT JOIN teachers AS teacher ON teacher.id = session.teacher_id
            INNER JOIN teaching_contexts AS context ON context.id = session.teaching_context_id
            INNER JOIN academic_periods AS period ON period.id = context.academic_period_id
            INNER JOIN groups AS group_record ON group_record.id = context.group_id
            LEFT JOIN activity_segments AS segment ON segment.session_id = session.id
            WHERE ($1::uuid IS NULL OR session.teacher_id = $1)
              AND ($2::text IS NULL OR session.state = $2)
              AND ($3::timestamptz IS NULL OR session.started_at >= $3)
              AND ($4::timestamptz IS NULL OR session.started_at <= $4)
              AND ($5::uuid IS NULL OR context.academic_period_id = $5)
              AND ($6::uuid IS NULL OR group_record.course_id = $6)
              AND ($7::uuid IS NULL OR context.group_id = $7)
              AND ($8::uuid IS NULL OR context.id = $8)
            GROUP BY session.id, teacher.email
            ORDER BY session.started_at DESC
            LIMIT $9 OFFSET $10
            "#,
        )
        .bind(query.teacher_id)
        .bind(state)
        .bind(query.started_from)
        .bind(query.started_to)
        .bind(query.academic_period_id)
        .bind(query.course_id)
        .bind(query.group_id)
        .bind(query.teaching_context_id)
        .bind(query.limit)
        .bind(query.offset)
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(summary_from_row).collect()
    }

    async fn find_active_by_teacher(
        &self,
        teacher_id: Uuid,
    ) -> Result<Option<ActivitySessionSummary>, RepositoryError> {
        let row = sqlx::query_as::<_, SessionSummaryRow>(
            r#"
            SELECT
                session.id,
                session.teacher_id,
                teacher.email AS teacher_email,
                session.teaching_context_id,
                session.state,
                session.capture_mode,
                session.started_at,
                session.ended_at,
                session.total_duration_seconds,
                COUNT(segment.id) AS segment_count
            FROM activity_sessions AS session
            LEFT JOIN teachers AS teacher ON teacher.id = session.teacher_id
            LEFT JOIN activity_segments AS segment ON segment.session_id = session.id
            WHERE session.teacher_id = $1
              AND session.state IN ('Started', 'Active', 'Paused')
            GROUP BY session.id, teacher.email
            ORDER BY session.updated_at DESC
            LIMIT 1
            "#,
        )
        .bind(teacher_id)
        .fetch_optional(&self.pool)
        .await?;

        row.map(summary_from_row).transpose()
    }

    async fn find_detail(
        &self,
        session_id: Uuid,
    ) -> Result<Option<ActivitySessionDetail>, RepositoryError> {
        let session = sqlx::query_as::<_, SessionDetailRow>(
            r#"
            SELECT session.id, session.teacher_id, teacher.email AS teacher_email,
                   session.teaching_context_id,
                   period.id AS period_id, period.code AS period_code,
                   period.label AS period_name, course.id AS course_id,
                   course.code AS course_code, course.name AS course_name,
                   group_record.id AS group_id, group_record.code AS group_code,
                   group_record.name AS group_name, session.state, session.capture_mode,
                   session.started_at, session.ended_at, session.total_duration_seconds,
                   session.version, session.created_at, session.updated_at
            FROM activity_sessions AS session
            LEFT JOIN teachers AS teacher ON teacher.id = session.teacher_id
            INNER JOIN teaching_contexts AS context ON context.id = session.teaching_context_id
            INNER JOIN academic_periods AS period ON period.id = context.academic_period_id
            INNER JOIN groups AS group_record ON group_record.id = context.group_id
            INNER JOIN courses AS course ON course.id = group_record.course_id
            WHERE session.id = $1
            "#,
        )
        .bind(session_id)
        .fetch_optional(&self.pool)
        .await?;

        let Some(session) = session else {
            return Ok(None);
        };

        let segments = sqlx::query_as::<_, SegmentDetailRow>(
            r#"
            SELECT segment.id, segment.activity_definition_id,
                   definition.name AS activity_name, segment.started_at,
                   segment.ended_at, segment.notes
            FROM activity_segments AS segment
            INNER JOIN activity_definitions AS definition
                ON definition.id = segment.activity_definition_id
            WHERE segment.session_id = $1
            ORDER BY segment.started_at
            "#,
        )
        .bind(session_id)
        .fetch_all(&self.pool)
        .await?;

        let events = sqlx::query_as::<_, EventHistoryRow>(
            r#"
            SELECT id, device_id, sequence_number, event_type,
                   occurred_at, payload_json
            FROM activity_events
            WHERE session_id = $1
            ORDER BY occurred_at, sequence_number
            "#,
        )
        .bind(session_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(Some(ActivitySessionDetail {
            id: session.id,
            teacher_id: session.teacher_id,
            teacher_email: session.teacher_email,
            teaching_context_id: session.teaching_context_id,
            period: crate::application::activity::activity_session_query_repository::ActivitySessionContextResource {
                id: session.period_id, code: session.period_code, name: session.period_name,
            },
            course: crate::application::activity::activity_session_query_repository::ActivitySessionContextResource {
                id: session.course_id, code: session.course_code, name: session.course_name,
            },
            group: crate::application::activity::activity_session_query_repository::ActivitySessionContextResource {
                id: session.group_id, code: session.group_code, name: session.group_name,
            },
            state: parse_state(&session.state)?,
            capture_mode: CaptureMode::try_from(session.capture_mode.as_str())
                .map_err(|error| RepositoryError::MappingError(error.to_string()))?,
            started_at: session.started_at,
            ended_at: session.ended_at,
            total_duration_seconds: session.total_duration_seconds,
            version: session.version,
            created_at: session.created_at,
            updated_at: session.updated_at,
            segments: segments
                .into_iter()
                .map(|row| ActivitySegmentDetail {
                    id: row.id,
                    activity_definition_id: row.activity_definition_id,
                    activity_name: row.activity_name,
                    started_at: row.started_at,
                    ended_at: row.ended_at,
                    notes: row.notes,
                })
                .collect(),
            events: events
                .into_iter()
                .map(|row| ActivityEventHistory {
                    id: row.id,
                    device_id: row.device_id,
                    sequence_number: row.sequence_number,
                    event_type: row.event_type,
                    occurred_at: row.occurred_at,
                    payload: row.payload_json,
                })
                .collect(),
        }))
    }
}
