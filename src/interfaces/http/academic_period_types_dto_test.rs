use crate::interfaces::http::academic_period_types_dto::{
    AcademicPeriodTypeListParams, CreateAcademicPeriodTypeDto, UpdateAcademicPeriodTypeDto,
};

#[test]
fn academic_period_type_dto_normalizes_and_validates_fields() {
    let command = CreateAcademicPeriodTypeDto {
        code: " semester_special ".to_string(),
        name: " Special semester ".to_string(),
    }
    .into_command()
    .unwrap();

    assert_eq!(command.code, "SEMESTER_SPECIAL");
    assert_eq!(command.name, "Special semester");

    let invalid = UpdateAcademicPeriodTypeDto {
        code: "invalid code".to_string(),
        name: "Name".to_string(),
    }
    .into_command();
    assert!(invalid.is_err());
}

#[test]
fn academic_period_type_list_params_validate_pagination_and_force_active() {
    let query = AcademicPeriodTypeListParams {
        active: Some(false),
        search: Some("  semester  ".to_string()),
        limit: None,
        offset: None,
    }
    .into_query(true)
    .unwrap();

    assert_eq!(query.active, Some(true));
    assert_eq!(query.search.as_deref(), Some("semester"));
    assert_eq!(query.limit, 20);
    assert_eq!(query.offset, 0);

    let invalid = AcademicPeriodTypeListParams {
        active: None,
        search: None,
        limit: Some(101),
        offset: Some(0),
    }
    .into_query(false);
    assert!(invalid.is_err());
}
