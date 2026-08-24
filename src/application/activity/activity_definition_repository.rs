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

pub struct ContextualActivityDefinitionQuery {
    pub teaching_context_id: Uuid,
    pub category_id: Option<Uuid>,
    pub search: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ContextualActivityModel {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ContextualActivityCategory {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub sort_order: i32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ContextualActivityDefinition {
    pub definition: ActivityDefinition,
    pub model: ContextualActivityModel,
    pub category: ContextualActivityCategory,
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

    async fn list_contextual(
        &self,
        query: &ContextualActivityDefinitionQuery,
    ) -> Result<Vec<ContextualActivityDefinition>, RepositoryError>;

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
