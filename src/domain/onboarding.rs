use std::fmt;

use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnboardingStatus {
    Pending,
    Completed,
}

impl fmt::Display for OnboardingStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pending => write!(formatter, "Pending"),
            Self::Completed => write!(formatter, "Completed"),
        }
    }
}

impl TryFrom<&str> for OnboardingStatus {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "Pending" => Ok(Self::Pending),
            "Completed" => Ok(Self::Completed),
            status => Err(format!("Unknown onboarding status: {status}.")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeacherOnboarding {
    pub teacher_id: Uuid,
    pub status: OnboardingStatus,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::OnboardingStatus;

    #[test]
    fn onboarding_status_supports_only_pending_and_completed() {
        assert_eq!(
            OnboardingStatus::try_from("Pending").unwrap(),
            OnboardingStatus::Pending
        );
        assert_eq!(
            OnboardingStatus::try_from("Completed").unwrap(),
            OnboardingStatus::Completed
        );
        assert!(OnboardingStatus::try_from("Unknown").is_err());
    }
}
