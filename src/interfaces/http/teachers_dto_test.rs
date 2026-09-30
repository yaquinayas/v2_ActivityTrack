use crate::interfaces::http::teachers_dto::UpsertTeacherDto;

#[test]
fn teacher_email_is_normalized_and_validated() {
    let normalized = UpsertTeacherDto {
        email: "  Teacher@Example.COM  ".to_string(),
    }
    .normalized_email()
    .unwrap();
    assert_eq!(normalized, "teacher@example.com");

    assert!(
        UpsertTeacherDto {
            email: "invalid".to_string(),
        }
        .normalized_email()
        .is_err()
    );
}
