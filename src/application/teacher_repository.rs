use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{activity::repository_error::RepositoryError, teacher::Teacher};

#[async_trait]
pub trait TeacherRepository {
    async fn upsert(&self, id: Uuid, email: &str) -> Result<Teacher, RepositoryError>;
}
