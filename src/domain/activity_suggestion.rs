use std::fmt;

use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivitySuggestionStatus {
    Pending,
    Approved,
    Rejected,
    Cancelled,
}

impl ActivitySuggestionStatus {
    pub fn can_be_changed_by_teacher(self) -> bool {
        self == Self::Pending
    }

    pub fn can_be_reviewed(self) -> bool {
        self == Self::Pending
    }
}

impl fmt::Display for ActivitySuggestionStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pending => write!(formatter, "Pending"),
            Self::Approved => write!(formatter, "Approved"),
            Self::Rejected => write!(formatter, "Rejected"),
            Self::Cancelled => write!(formatter, "Cancelled"),
        }
    }
}

impl TryFrom<&str> for ActivitySuggestionStatus {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "Pending" => Ok(Self::Pending),
            "Approved" => Ok(Self::Approved),
            "Rejected" => Ok(Self::Rejected),
            "Cancelled" => Ok(Self::Cancelled),
            status => Err(format!("Unknown activity suggestion status: {status}.")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivitySuggestion {
    pub id: Uuid,
    pub teacher_id: Uuid,
    pub teacher_email: Option<String>,
    pub category_id: Uuid,
    pub teaching_context_id: Uuid,
    pub category_code: String,
    pub category_name: String,
    pub model_id: Uuid,
    pub model_code: String,
    pub model_name: String,
    pub proposed_name: String,
    pub proposed_description: Option<String>,
    pub status: ActivitySuggestionStatus,
    pub review_comment: Option<String>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub reviewed_by: Option<Uuid>,
    pub created_activity_definition_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::ActivitySuggestionStatus;

    #[test]
    fn activity_suggestion_status_supports_the_four_agreed_states() {
        for status in ["Pending", "Approved", "Rejected", "Cancelled"] {
            assert!(ActivitySuggestionStatus::try_from(status).is_ok());
        }
        assert!(ActivitySuggestionStatus::try_from("Unknown").is_err());
    }

    #[test]
    fn only_pending_suggestions_can_be_changed_or_reviewed() {
        assert!(ActivitySuggestionStatus::Pending.can_be_changed_by_teacher());
        assert!(ActivitySuggestionStatus::Pending.can_be_reviewed());

        for status in [
            ActivitySuggestionStatus::Approved,
            ActivitySuggestionStatus::Rejected,
            ActivitySuggestionStatus::Cancelled,
        ] {
            assert!(!status.can_be_changed_by_teacher());
            assert!(!status.can_be_reviewed());
        }
    }
}
