use async_trait::async_trait;
use chrono::NaiveDate;
use uuid::Uuid;

use crate::domain::{
    academic::teaching_context::TeachingContext, activity::repository_error::RepositoryError,
};

pub struct TeachingContextQuery {
    pub teacher_id: Option<Uuid>,
    pub academic_period_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
    pub active: Option<bool>,
    pub limit: i64,
    pub offset: i64,
}

pub struct CreateTeachingContext {
    pub teacher_id: Uuid,
    pub academic_period_id: Uuid,
    pub group_id: Uuid,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CurrentTeachingContextPeriod {
    pub id: Uuid,
    pub code: String,
    pub label: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CurrentTeachingContextCourse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CurrentTeachingContextGroup {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct CurrentTeachingContext {
    pub id: Uuid,
    pub period: CurrentTeachingContextPeriod,
    pub course: CurrentTeachingContextCourse,
    pub group: CurrentTeachingContextGroup,
}

#[async_trait]
pub trait TeachingContextRepository {
    async fn list(
        &self,
        query: &TeachingContextQuery,
    ) -> Result<Vec<TeachingContext>, RepositoryError>;

    async fn find_by_id(&self, id: Uuid) -> Result<Option<TeachingContext>, RepositoryError>;

    async fn list_current_by_teacher(
        &self,
        teacher_id: Uuid,
    ) -> Result<Vec<CurrentTeachingContext>, RepositoryError>;

    async fn create(
        &self,
        command: &CreateTeachingContext,
    ) -> Result<TeachingContext, RepositoryError>;

    async fn set_active(&self, id: Uuid, active: bool) -> Result<TeachingContext, RepositoryError>;

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}
