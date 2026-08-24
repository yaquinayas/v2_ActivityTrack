use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{academic::group::Group, activity::repository_error::RepositoryError};

pub struct GroupQuery {
    pub course_id: Uuid,
    pub active: Option<bool>,
    pub search: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

pub struct CreateGroup {
    pub course_id: Uuid,
    pub code: String,
    pub name: String,
}

pub struct UpdateGroup {
    pub code: String,
    pub name: String,
}

#[async_trait]
pub trait GroupRepository {
    async fn list(&self, query: &GroupQuery) -> Result<Vec<Group>, RepositoryError>;

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Group>, RepositoryError>;

    async fn create(&self, command: &CreateGroup) -> Result<Group, RepositoryError>;

    async fn update(&self, id: Uuid, command: &UpdateGroup) -> Result<Group, RepositoryError>;

    async fn set_active(&self, id: Uuid, active: bool) -> Result<Group, RepositoryError>;

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}
