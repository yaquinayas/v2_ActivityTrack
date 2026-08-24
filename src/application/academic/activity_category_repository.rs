use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{
    academic::activity_category::ActivityCategory, activity::repository_error::RepositoryError,
};

pub struct ActivityCategoryQuery {
    pub model_id: Uuid,
    pub active: Option<bool>,
    pub search: Option<String>,
    pub effective_only: bool,
    pub limit: i64,
    pub offset: i64,
}

pub struct CreateActivityCategory {
    pub model_id: Uuid,
    pub code: String,
    pub name: String,
    pub sort_order: i32,
}

pub struct UpdateActivityCategory {
    pub code: String,
    pub name: String,
    pub sort_order: i32,
}

#[async_trait]
pub trait ActivityCategoryRepository {
    async fn list(
        &self,
        query: &ActivityCategoryQuery,
    ) -> Result<Vec<ActivityCategory>, RepositoryError>;
    async fn find_by_id(
        &self,
        id: Uuid,
        effective_only: bool,
    ) -> Result<Option<ActivityCategory>, RepositoryError>;
    async fn create(
        &self,
        command: &CreateActivityCategory,
    ) -> Result<ActivityCategory, RepositoryError>;
    async fn update(
        &self,
        id: Uuid,
        command: &UpdateActivityCategory,
    ) -> Result<ActivityCategory, RepositoryError>;
    async fn set_active(&self, id: Uuid, active: bool)
    -> Result<ActivityCategory, RepositoryError>;
    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}
