use uuid::Uuid;

use super::activity_availabilities_dto::{
    ActivityAvailabilityListParams, CreateActivityAvailabilityDto,
};
use crate::application::academic::activity_availability_repository::CreateActivityAvailability;

#[test]
fn list_params_apply_defaults_and_filters() {
    let activity_id = Uuid::new_v4();
    let course_id = Uuid::new_v4();
    let query = ActivityAvailabilityListParams {
        activity_id: Some(activity_id),
        academic_period_id: None,
        course_id: Some(course_id),
        group_id: None,
        active: Some(true),
        limit: None,
        offset: None,
    }
    .into_query()
    .unwrap();

    assert_eq!(query.activity_id, Some(activity_id));
    assert_eq!(query.course_id, Some(course_id));
    assert_eq!(query.active, Some(true));
    assert_eq!(query.limit, 20);
    assert_eq!(query.offset, 0);
}

#[test]
fn create_dto_maps_to_command() {
    let dto = CreateActivityAvailabilityDto {
        activity_id: Uuid::new_v4(),
        academic_period_id: Uuid::new_v4(),
        group_id: Uuid::new_v4(),
    };
    let expected = (dto.activity_id, dto.academic_period_id, dto.group_id);
    let command: CreateActivityAvailability = dto.into();

    assert_eq!(
        (
            command.activity_id,
            command.academic_period_id,
            command.group_id
        ),
        expected
    );
}
