use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::onboarding::{OnboardingStatus, TeacherOnboarding};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateOnboardingDto {
    pub status: String,
}

impl UpdateOnboardingDto {
    pub fn validate(self) -> Result<(), String> {
        match self.status.as_str() {
            "Completed" => Ok(()),
            "Pending" => Err("Completed onboarding cannot return to Pending.".to_string()),
            _ => Err("status must be Completed.".to_string()),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct TeacherOnboardingDto {
    pub teacher_id: Uuid,
    pub status: String,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<TeacherOnboarding> for TeacherOnboardingDto {
    fn from(onboarding: TeacherOnboarding) -> Self {
        Self {
            teacher_id: onboarding.teacher_id,
            status: match onboarding.status {
                OnboardingStatus::Pending => "Pending".to_string(),
                OnboardingStatus::Completed => "Completed".to_string(),
            },
            completed_at: onboarding.completed_at,
            created_at: onboarding.created_at,
            updated_at: onboarding.updated_at,
        }
    }
}
