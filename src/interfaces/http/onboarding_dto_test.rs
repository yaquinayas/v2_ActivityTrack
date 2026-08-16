use crate::interfaces::http::onboarding_dto::UpdateOnboardingDto;

#[test]
fn onboarding_update_accepts_only_completed() {
    assert!(
        UpdateOnboardingDto {
            status: "Completed".to_string(),
        }
        .validate()
        .is_ok()
    );
    assert!(
        UpdateOnboardingDto {
            status: "Pending".to_string(),
        }
        .validate()
        .is_err()
    );
    assert!(
        UpdateOnboardingDto {
            status: "Unknown".to_string(),
        }
        .validate()
        .is_err()
    );
}
