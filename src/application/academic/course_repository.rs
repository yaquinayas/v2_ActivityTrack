use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::{academic::course::Course, activity::repository_error::RepositoryError};

pub struct CourseQuery {
    pub active: Option<bool>,
    pub search: Option<String>,
    pub limit: i64,
    pub offset: i64,
}

pub struct CreateCourse {
    pub code: String,
    pub name: String,
}

pub struct UpdateCourse {
    pub code: String,
    pub name: String,
}

#[async_trait]
pub trait CourseRepository {
    async fn list(&self, query: &CourseQuery) -> Result<Vec<Course>, RepositoryError>;

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Course>, RepositoryError>;

    async fn create(&self, command: &CreateCourse) -> Result<Course, RepositoryError>;

    async fn update(&self, id: Uuid, command: &UpdateCourse) -> Result<Course, RepositoryError>;

    async fn set_active(&self, id: Uuid, active: bool) -> Result<Course, RepositoryError>;

    async fn delete(&self, id: Uuid) -> Result<(), RepositoryError>;
}
