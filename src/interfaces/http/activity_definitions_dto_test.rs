use crate::interfaces::http::activity_definitions_dto::{
    ActivityDefinitionListParams, CreateActivityDefinitionDto,
};

#[test]
fn list_params_apply_defaults_and_force_active_for_teacher() {
    let query = ActivityDefinitionListParams {
        teaching_context_id: None,
        category_id: None,
        active: Some(false),
        search: Some("  planning  ".to_string()),
        limit: None,
        offset: None,
    }
    .into_query(true)
    .unwrap();

    assert_eq!(query.active, Some(true));
    assert_eq!(query.search.as_deref(), Some("planning"));
    assert_eq!(query.limit, 20);
    assert_eq!(query.offset, 0);
}

#[test]
fn list_params_preserve_admin_filter_and_reject_invalid_pagination() {
    let query = ActivityDefinitionListParams {
        teaching_context_id: None,
        category_id: None,
        active: Some(false),
        search: None,
        limit: Some(100),
        offset: Some(10),
    }
    .into_query(false)
    .unwrap();

    assert_eq!(query.active, Some(false));
    assert_eq!(query.limit, 100);
    assert_eq!(query.offset, 10);

    let invalid = ActivityDefinitionListParams {
        teaching_context_id: None,
        category_id: None,
        active: None,
        search: None,
        limit: Some(101),
        offset: None,
    };
    assert!(invalid.into_query(false).is_err());
}

#[test]
fn contextual_list_params_keep_context_category_and_pagination() {
    let context_id = uuid::Uuid::new_v4();
    let category_id = uuid::Uuid::new_v4();
    let query = ActivityDefinitionListParams {
        teaching_context_id: Some(context_id),
        category_id: Some(category_id),
        active: Some(false),
        search: Some("  design  ".to_string()),
        limit: Some(25),
        offset: Some(5),
    }
    .into_contextual_query(context_id)
    .unwrap();

    assert_eq!(query.teaching_context_id, context_id);
    assert_eq!(query.category_id, Some(category_id));
    assert_eq!(query.search.as_deref(), Some("design"));
    assert_eq!(query.limit, 25);
    assert_eq!(query.offset, 5);
}

#[test]
fn create_dto_validates_and_normalizes_catalog_fields() {
    let category_id = uuid::Uuid::new_v4();
    let command = CreateActivityDefinitionDto {
        code: "  COURSE_PLANNING-1  ".to_string(),
        name: "  Course planning  ".to_string(),
        description: Some("   ".to_string()),
        category_id,
    }
    .into_command()
    .unwrap();

    assert_eq!(command.code, "COURSE_PLANNING-1");
    assert_eq!(command.name, "Course planning");
    assert_eq!(command.description, None);
    assert_eq!(command.category_id, category_id);

    let invalid_code = CreateActivityDefinitionDto {
        code: "lowercase".to_string(),
        name: "Valid name".to_string(),
        description: None,
        category_id,
    };
    assert!(invalid_code.into_command().is_err());

    let invalid_name = CreateActivityDefinitionDto {
        code: "VALID_CODE".to_string(),
        name: "   ".to_string(),
        description: None,
        category_id,
    };
    assert!(invalid_name.into_command().is_err());
}
