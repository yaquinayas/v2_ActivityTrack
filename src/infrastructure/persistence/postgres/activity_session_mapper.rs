use uuid::Uuid;

use crate::domain::activity::repository_error::RepositoryError;
use crate::{
    domain::activity::{
        activity_segment::ActivitySegment, activity_session::ActivitySession,
        session_state::SessionState,
    },
    infrastructure::persistence::postgres::models::{ActivitySegmentRow, ActivitySessionRow},
};

pub fn session_to_row(session: &ActivitySession) -> ActivitySessionRow {
    ActivitySessionRow {
        id: session.id,
        teacher_id: session.teacher_id,
        teaching_context_id: session.teaching_context_id,
        state: session.state.to_string(),
        capture_mode: session.capture_mode.to_string(),
        started_at: session.started_at,
        ended_at: session.ended_at,
        total_duration_seconds: session.total_duration_seconds,
        version: session.version as i32,
        created_at: session.created_at,
        updated_at: session.updated_at,
    }
}

pub fn segment_to_row(session_id: Uuid, segment: &ActivitySegment) -> ActivitySegmentRow {
    ActivitySegmentRow {
        id: segment.id,
        session_id,
        activity_definition_id: segment.activity_definition_id,
        started_at: segment.started_at,
        ended_at: segment.ended_at,
        notes: segment.notes.clone(),
        version: segment.version as i32,
        created_at: segment.created_at,
        updated_at: segment.updated_at,
    }
}

fn segment_from_row(row: ActivitySegmentRow) -> ActivitySegment {
    ActivitySegment::rehydrate(
        row.id,
        row.activity_definition_id,
        row.started_at,
        row.ended_at,
        row.notes,
        row.version as i32,
        row.created_at,
        row.updated_at,
    )
}

pub fn session_from_rows(
    session_row: ActivitySessionRow,
    segment_rows: Vec<ActivitySegmentRow>,
) -> Result<ActivitySession, RepositoryError> {
    let state = SessionState::try_from(session_row.state.as_str())
        .map_err(|e| RepositoryError::MappingError(e.to_string()))?;
    let capture_mode = crate::domain::activity::capture_mode::CaptureMode::try_from(
        session_row.capture_mode.as_str(),
    )
    .map_err(|e| RepositoryError::MappingError(e.to_string()))?;

    let segments = segment_rows
        .into_iter()
        .map(segment_from_row)
        .collect::<Vec<ActivitySegment>>();

    Ok(ActivitySession::rehydrate(
        session_row.id,
        session_row.teacher_id,
        session_row.teaching_context_id,
        state,
        capture_mode,
        session_row.started_at,
        session_row.ended_at,
        session_row.total_duration_seconds,
        session_row.version as i32,
        session_row.created_at,
        session_row.updated_at,
        segments,
    ))
}
