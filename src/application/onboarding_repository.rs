use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{activity::repository_error::RepositoryError, onboarding::TeacherOnboarding};

#[async_trait]
pub trait OnboardingRepository {
    async fn get_or_create(&self, teacher_id: Uuid) -> Result<TeacherOnboarding, RepositoryError>;

    async fn complete(&self, teacher_id: Uuid) -> Result<TeacherOnboarding, RepositoryError>;
}
