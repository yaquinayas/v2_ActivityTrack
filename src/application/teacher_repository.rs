use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{activity::repository_error::RepositoryError, teacher::Teacher};

#[async_trait]
pub trait TeacherRepository {
    async fn list(&self) -> Result<Vec<Teacher>, RepositoryError>;

    async fn upsert(&self, id: Uuid, email: &str) -> Result<Teacher, RepositoryError>;
}
