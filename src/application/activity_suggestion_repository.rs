use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::{
    activity::repository_error::RepositoryError,
    activity_suggestion::{ActivitySuggestion, ActivitySuggestionStatus},
};

pub struct ActivitySuggestionQuery {
    pub teacher_id: Option<Uuid>,
    pub status: Option<ActivitySuggestionStatus>,
    pub created_from: Option<DateTime<Utc>>,
    pub created_to: Option<DateTime<Utc>>,
    pub limit: i64,
    pub offset: i64,
}

pub struct CreateActivitySuggestion {
    pub teacher_id: Uuid,
    pub category_id: Uuid,
    pub teaching_context_id: Uuid,
    pub proposed_name: String,
    pub proposed_description: Option<String>,
}

pub struct UpdateActivitySuggestion {
    pub proposed_name: String,
    pub proposed_description: Option<String>,
}

pub enum ReviewActivitySuggestion {
    Approve {
        review_comment: String,
        code: String,
        name: String,
        description: Option<String>,
    },
    Reject {
        review_comment: String,
    },
}

#[async_trait]
pub trait ActivitySuggestionRepository {
    async fn create(
        &self,
        command: &CreateActivitySuggestion,
    ) -> Result<ActivitySuggestion, RepositoryError>;

    async fn list(
        &self,
        query: &ActivitySuggestionQuery,
    ) -> Result<Vec<ActivitySuggestion>, RepositoryError>;

    async fn find_by_id(&self, id: Uuid) -> Result<Option<ActivitySuggestion>, RepositoryError>;

    async fn update_pending(
        &self,
        id: Uuid,
        teacher_id: Uuid,
        command: &UpdateActivitySuggestion,
    ) -> Result<ActivitySuggestion, RepositoryError>;

    async fn remove_by_teacher(&self, id: Uuid, teacher_id: Uuid) -> Result<(), RepositoryError>;

    async fn review_pending(
        &self,
        id: Uuid,
        reviewed_by: Uuid,
        review: &ReviewActivitySuggestion,
    ) -> Result<ActivitySuggestion, RepositoryError>;
}
