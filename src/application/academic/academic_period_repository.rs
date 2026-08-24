use async_trait::async_trait;
use chrono::NaiveDate;
use uuid::Uuid;

use crate::domain::{
    academic::academic_period::AcademicPeriod, activity::repository_error::RepositoryError,
};

pub struct AcademicPeriodQuery {
    pub active: Option<bool>,
    pub search: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

pub struct CreateAcademicPeriod {
    pub code: String,
    pub label: String,
    pub academic_period_type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

pub struct UpdateAcademicPeriod {
    pub code: String,
    pub label: String,
    pub academic_period_type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

#[async_trait]
pub trait AcademicPeriodRepository {
    async fn list(
        &self,
        query: &AcademicPeriodQuery,
    ) -> Result<Vec<AcademicPeriod>, RepositoryError>;

    async fn find_by_id(&self, id: Uuid) -> Result<Option<AcademicPeriod>, RepositoryError>;

    async fn create(
        &self,
        command: &CreateAcademicPeriod,
    ) -> Result<AcademicPeriod, RepositoryError>;

    async fn update(
        &self,
        id: Uuid,
        command: &UpdateAcademicPeriod,
    ) -> Result<AcademicPeriod, RepositoryError>;

    async fn set_active(&self, id: Uuid, active: bool) -> Result<AcademicPeriod, RepositoryError>;

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}
