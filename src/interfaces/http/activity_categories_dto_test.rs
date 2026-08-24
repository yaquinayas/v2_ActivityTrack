use uuid::Uuid;

use crate::interfaces::http::activity_categories_dto::{
    ActivityCategoryListParams, CreateActivityCategoryDto, UpdateActivityCategoryDto,
};

#[test]
fn activity_category_dto_normalizes_fields_and_keeps_model_immutable_on_update() {
    let model_id = Uuid::new_v4();
    let create = CreateActivityCategoryDto {
        model_id,
        code: " analysis_test ".to_string(),
        name: " Analysis test ".to_string(),
        sort_order: 1,
    }
    .into_command()
    .unwrap();
    assert_eq!(create.model_id, model_id);
    assert_eq!(create.code, "ANALYSIS_TEST");

    let update = UpdateActivityCategoryDto {
        code: " design_test ".to_string(),
        name: " Design test ".to_string(),
        sort_order: 2,
    }
    .into_command()
    .unwrap();
    assert_eq!(update.code, "DESIGN_TEST");
    assert_eq!(update.sort_order, 2);
}

#[test]
fn activity_category_list_params_force_effective_active_for_teacher() {
    let model_id = Uuid::new_v4();
    let query = ActivityCategoryListParams {
        model_id,
        active: Some(false),
        search: Some(" analysis ".to_string()),
        limit: None,
        offset: None,
    }
    .into_query(true)
    .unwrap();
    assert_eq!(query.model_id, model_id);
    assert_eq!(query.active, Some(true));
    assert!(query.effective_only);
    assert_eq!(query.search.as_deref(), Some("analysis"));

    assert!(
        UpdateActivityCategoryDto {
            code: "TEST".to_string(),
            name: "Test".to_string(),
            sort_order: 0,
        }
        .into_command()
        .is_err()
    );
}
