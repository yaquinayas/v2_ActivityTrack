use uuid::Uuid;

use crate::interfaces::http::teaching_contexts_dto::{
    CreateTeachingContextDto, TeachingContextListParams,
};

#[test]
fn teaching_context_dto_maps_identity_without_course_id() {
    let teacher_id = Uuid::new_v4();
    let academic_period_id = Uuid::new_v4();
    let group_id = Uuid::new_v4();
    let command: crate::application::academic::teaching_context_repository::CreateTeachingContext =
        CreateTeachingContextDto {
            teacher_id,
            academic_period_id,
            group_id,
        }
        .into();

    assert_eq!(command.teacher_id, teacher_id);
    assert_eq!(command.academic_period_id, academic_period_id);
    assert_eq!(command.group_id, group_id);
}

#[test]
fn teaching_context_list_params_validate_pagination_and_keep_filters() {
    let teacher_id = Uuid::new_v4();
    let course_id = Uuid::new_v4();
    let query = TeachingContextListParams {
        teacher_id: Some(teacher_id),
        academic_period_id: None,
        course_id: Some(course_id),
        group_id: None,
        active: Some(false),
        limit: None,
        offset: None,
    }
    .into_query()
    .unwrap();

    assert_eq!(query.teacher_id, Some(teacher_id));
    assert_eq!(query.course_id, Some(course_id));
    assert_eq!(query.active, Some(false));
    assert_eq!(query.limit, 20);
    assert_eq!(query.offset, 0);
}
