use uuid::Uuid;

use crate::{
    application::activity_suggestion_repository::ReviewActivitySuggestion,
    domain::activity_suggestion::ActivitySuggestionStatus,
    interfaces::http::activity_suggestions_dto::{
        ActivitySuggestionListParams, CreateActivitySuggestionDto, ReviewActivitySuggestionDto,
    },
};

#[test]
fn suggestion_list_params_force_teacher_scope_and_validate_filters() {
    let authenticated_teacher = Uuid::new_v4();
    let query = ActivitySuggestionListParams {
        status: Some("Pending".to_string()),
        teacher_id: Some(Uuid::new_v4()),
        created_from: None,
        created_to: None,
        limit: None,
        offset: None,
    }
    .into_query(Some(authenticated_teacher))
    .unwrap();

    assert_eq!(query.teacher_id, Some(authenticated_teacher));
    assert_eq!(query.status, Some(ActivitySuggestionStatus::Pending));
    assert_eq!(query.limit, 20);
    assert_eq!(query.offset, 0);
}

#[test]
fn suggestion_create_normalizes_fields_and_rejects_empty_name() {
    let category_id = Uuid::new_v4();
    let teaching_context_id = Uuid::new_v4();
    let command = CreateActivitySuggestionDto {
        category_id,
        teaching_context_id,
        proposed_name: "  New activity  ".to_string(),
        proposed_description: Some("   ".to_string()),
    }
    .into_command(Uuid::new_v4())
    .unwrap();
    assert_eq!(command.proposed_name, "New activity");
    assert_eq!(command.proposed_description, None);
    assert_eq!(command.category_id, category_id);
    assert_eq!(command.teaching_context_id, teaching_context_id);

    assert!(
        CreateActivitySuggestionDto {
            category_id,
            teaching_context_id,
            proposed_name: " ".to_string(),
            proposed_description: None,
        }
        .into_command(Uuid::new_v4())
        .is_err()
    );
}

#[test]
fn suggestion_review_validates_approved_and_rejected_payloads() {
    let approved = ReviewActivitySuggestionDto {
        status: "Approved".to_string(),
        review_comment: "Approved after review".to_string(),
        code: Some("NEW_ACTIVITY".to_string()),
        name: Some("New activity".to_string()),
        description: None,
    }
    .into_command()
    .unwrap();
    assert!(matches!(approved, ReviewActivitySuggestion::Approve { .. }));

    let rejected = ReviewActivitySuggestionDto {
        status: "Rejected".to_string(),
        review_comment: "Duplicated concept".to_string(),
        code: None,
        name: None,
        description: None,
    }
    .into_command()
    .unwrap();
    assert!(matches!(rejected, ReviewActivitySuggestion::Reject { .. }));

    assert!(
        ReviewActivitySuggestionDto {
            status: "Approved".to_string(),
            review_comment: "Approved".to_string(),
            code: None,
            name: None,
            description: None,
        }
        .into_command()
        .is_err()
    );
}
