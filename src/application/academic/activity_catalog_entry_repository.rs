use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{
    academic::activity_catalog_entry::ActivityCatalogEntry,
    activity::repository_error::RepositoryError,
};

pub struct ActivityCatalogEntryQuery {
    pub activity_id: Option<Uuid>,
    pub model_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub active: Option<bool>,
    pub search: Option<String>,
    pub effective_only: bool,
    pub limit: i64,
    pub offset: i64,
}

pub struct CreateActivityCatalogEntry {
    pub activity_id: Uuid,
    pub model_id: Uuid,
    pub category_id: Uuid,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ActivityCatalogEntryActivity {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ActivityCatalogEntryModel {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ActivityCatalogEntryCategory {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub sort_order: i32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ActivityCatalogEntryDetail {
    pub entry: ActivityCatalogEntry,
    pub activity: ActivityCatalogEntryActivity,
    pub model: ActivityCatalogEntryModel,
    pub category: ActivityCatalogEntryCategory,
}

#[async_trait]
pub trait ActivityCatalogEntryRepository {
    async fn list(
        &self,
        query: &ActivityCatalogEntryQuery,
    ) -> Result<Vec<ActivityCatalogEntryDetail>, RepositoryError>;
    async fn find_by_id(
        &self,
        id: Uuid,
        effective_only: bool,
    ) -> Result<Option<ActivityCatalogEntryDetail>, RepositoryError>;
    async fn create(
        &self,
        command: &CreateActivityCatalogEntry,
    ) -> Result<ActivityCatalogEntryDetail, RepositoryError>;
    async fn set_active(
        &self,
        id: Uuid,
        active: bool,
    ) -> Result<ActivityCatalogEntryDetail, RepositoryError>;
    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}
