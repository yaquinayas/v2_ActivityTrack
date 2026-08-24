use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{
    academic::pedagogical_model::PedagogicalModel, activity::repository_error::RepositoryError,
};

pub struct PedagogicalModelQuery {
    pub active: Option<bool>,
    pub search: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

pub struct CreatePedagogicalModel {
    pub code: String,
    pub name: String,
}

pub struct UpdatePedagogicalModel {
    pub code: String,
    pub name: String,
}

#[async_trait]
pub trait PedagogicalModelRepository {
    async fn list(
        &self,
        query: &PedagogicalModelQuery,
    ) -> Result<Vec<PedagogicalModel>, RepositoryError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<PedagogicalModel>, RepositoryError>;
    async fn create(
        &self,
        command: &CreatePedagogicalModel,
    ) -> Result<PedagogicalModel, RepositoryError>;
    async fn update(
        &self,
        id: Uuid,
        command: &UpdatePedagogicalModel,
    ) -> Result<PedagogicalModel, RepositoryError>;
    async fn set_active(&self, id: Uuid, active: bool)
    -> Result<PedagogicalModel, RepositoryError>;
    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}
