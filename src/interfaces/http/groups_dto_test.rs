use uuid::Uuid;

use crate::interfaces::http::groups_dto::{CreateGroupDto, GroupListParams, UpdateGroupDto};

#[test]
fn group_dto_normalizes_fields_and_keeps_course_immutable_on_update() {
    let course_id = Uuid::new_v4();
    let create = CreateGroupDto {
        course_id,
        code: " a ".to_string(),
        name: " Group A ".to_string(),
    }
    .into_command()
    .unwrap();
    assert_eq!(create.course_id, course_id);
    assert_eq!(create.code, "A");
    assert_eq!(create.name, "Group A");

    let update = UpdateGroupDto {
        code: " b ".to_string(),
        name: " Group B ".to_string(),
    }
    .into_command()
    .unwrap();
    assert_eq!(update.code, "B");
    assert_eq!(update.name, "Group B");
}

#[test]
fn group_list_params_require_course_and_force_active() {
    let course_id = Uuid::new_v4();
    let query = GroupListParams {
        course_id,
        active: Some(false),
        search: Some(" a ".to_string()),
        limit: None,
        offset: None,
    }
    .into_query(true)
    .unwrap();
    assert_eq!(query.course_id, course_id);
    assert_eq!(query.active, Some(true));
    assert_eq!(query.search.as_deref(), Some("a"));
}
