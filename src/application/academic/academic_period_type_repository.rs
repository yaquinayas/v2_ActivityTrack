use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{
    academic::academic_period_type::AcademicPeriodType, activity::repository_error::RepositoryError,
};

pub struct AcademicPeriodTypeQuery {
    pub active: Option<bool>,
    pub search: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

pub struct CreateAcademicPeriodType {
    pub code: String,
    pub name: String,
}

pub struct UpdateAcademicPeriodType {
    pub code: String,
    pub name: String,
}

#[async_trait]
pub trait AcademicPeriodTypeRepository {
    async fn list(
        &self,
        query: &AcademicPeriodTypeQuery,
    ) -> Result<Vec<AcademicPeriodType>, RepositoryError>;

    async fn find_by_id(&self, id: Uuid) -> Result<Option<AcademicPeriodType>, RepositoryError>;

    async fn create(
        &self,
        command: &CreateAcademicPeriodType,
    ) -> Result<AcademicPeriodType, RepositoryError>;

    async fn update(
        &self,
        id: Uuid,
        command: &UpdateAcademicPeriodType,
    ) -> Result<AcademicPeriodType, RepositoryError>;

    async fn set_active(
        &self,
        id: Uuid,
        active: bool,
    ) -> Result<AcademicPeriodType, RepositoryError>;

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}
