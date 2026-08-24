use crate::interfaces::http::courses_dto::{CourseListParams, CreateCourseDto};

#[test]
fn course_dto_normalizes_and_validates_fields() {
    let command = CreateCourseDto {
        code: " prog-i ".to_string(),
        name: " Programming I ".to_string(),
    }
    .into_command()
    .unwrap();
    assert_eq!(command.code, "PROG-I");
    assert_eq!(command.name, "Programming I");

    assert!(
        CreateCourseDto {
            code: "invalid code".to_string(),
            name: "Course".to_string(),
        }
        .into_command()
        .is_err()
    );
}

#[test]
fn course_list_params_apply_defaults_and_force_active() {
    let query = CourseListParams {
        active: Some(false),
        search: Some(" programming ".to_string()),
        limit: None,
        offset: None,
    }
    .into_query(true)
    .unwrap();
    assert_eq!(query.active, Some(true));
    assert_eq!(query.search.as_deref(), Some("programming"));
    assert_eq!(query.limit, 20);
    assert_eq!(query.offset, 0);
}
