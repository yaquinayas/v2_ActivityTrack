use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::{
    domain::activity::session_state::SessionState,
    interfaces::http::activity_sessions_dto::ActivitySessionHistoryParams,
};

#[test]
fn history_params_apply_defaults_and_teacher_scope() {
    let teacher_id = Uuid::new_v4();
    let query = ActivitySessionHistoryParams {
        state: None,
        started_from: None,
        started_to: None,
        limit: None,
        offset: None,
    }
    .into_query(Some(teacher_id))
    .unwrap();

    assert_eq!(query.teacher_id, Some(teacher_id));
    assert_eq!(query.limit, 20);
    assert_eq!(query.offset, 0);
}

#[test]
fn history_params_parse_filters() {
    let started_from = Utc::now() - Duration::days(1);
    let started_to = Utc::now();
    let query = ActivitySessionHistoryParams {
        state: Some("Completed".to_string()),
        started_from: Some(started_from),
        started_to: Some(started_to),
        limit: Some(100),
        offset: Some(10),
    }
    .into_query(None)
    .unwrap();

    assert_eq!(query.teacher_id, None);
    assert_eq!(query.state, Some(SessionState::Completed));
    assert_eq!(query.started_from, Some(started_from));
    assert_eq!(query.started_to, Some(started_to));
    assert_eq!(query.limit, 100);
    assert_eq!(query.offset, 10);
}

#[test]
fn history_params_reject_invalid_values() {
    let invalid_limit = ActivitySessionHistoryParams {
        state: None,
        started_from: None,
        started_to: None,
        limit: Some(101),
        offset: None,
    };
    assert!(invalid_limit.into_query(None).is_err());

    let invalid_state = ActivitySessionHistoryParams {
        state: Some("Unknown".to_string()),
        started_from: None,
        started_to: None,
        limit: None,
        offset: None,
    };
    assert!(invalid_state.into_query(None).is_err());
}
