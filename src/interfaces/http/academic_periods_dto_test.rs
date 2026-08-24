use chrono::NaiveDate;
use uuid::Uuid;

use crate::interfaces::http::academic_periods_dto::{
    AcademicPeriodListParams, CreateAcademicPeriodDto,
};

#[test]
fn academic_period_dto_normalizes_fields_and_validates_date_range() {
    let type_id = Uuid::new_v4();
    let command = CreateAcademicPeriodDto {
        code: " 2026-a ".to_string(),
        label: " Academic period 2026-A ".to_string(),
        academic_period_type_id: type_id,
        start_date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        end_date: NaiveDate::from_ymd_opt(2026, 6, 30).unwrap(),
    }
    .into_command()
    .unwrap();

    assert_eq!(command.code, "2026-A");
    assert_eq!(command.label, "Academic period 2026-A");
    assert_eq!(command.academic_period_type_id, type_id);

    let invalid = CreateAcademicPeriodDto {
        code: "2026-B".to_string(),
        label: "Invalid".to_string(),
        academic_period_type_id: type_id,
        start_date: NaiveDate::from_ymd_opt(2026, 7, 1).unwrap(),
        end_date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
    }
    .into_command();
    assert!(invalid.is_err());
}

#[test]
fn academic_period_list_params_apply_defaults_and_force_active() {
    let query = AcademicPeriodListParams {
        active: Some(false),
        search: Some("  2026  ".to_string()),
        limit: None,
        offset: None,
    }
    .into_query(true)
    .unwrap();

    assert_eq!(query.active, Some(true));
    assert_eq!(query.search.as_deref(), Some("2026"));
    assert_eq!(query.limit, 20);
    assert_eq!(query.offset, 0);
}
