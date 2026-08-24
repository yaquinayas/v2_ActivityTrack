use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::activity::{
    activity_definition::ActivityDefinition, repository_error::RepositoryError,
};

pub struct ActivityDefinitionQuery {
    pub active: Option<bool>,
    pub search: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

pub struct CreateActivityDefinition {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

pub struct CreateClassifiedActivityDefinition {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Uuid,
}

pub struct UpdateActivityDefinition {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

#[async_trait]
pub trait ActivityDefinitionRepository {
    async fn list(
        &self,
        query: &ActivityDefinitionQuery,
    ) -> Result<Vec<ActivityDefinition>, RepositoryError>;

    async fn find_by_id(&self, id: Uuid) -> Result<Option<ActivityDefinition>, RepositoryError>;

    async fn create(
        &self,
        command: &CreateActivityDefinition,
    ) -> Result<ActivityDefinition, RepositoryError>;

    async fn update(
        &self,
        id: Uuid,
        command: &UpdateActivityDefinition,
    ) -> Result<ActivityDefinition, RepositoryError>;

    async fn set_active(
        &self,
        id: Uuid,
        active: bool,
    ) -> Result<ActivityDefinition, RepositoryError>;

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}
