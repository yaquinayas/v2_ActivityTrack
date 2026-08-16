use sqlx::{PgPool, Postgres, Transaction};
use tokio::sync::Mutex;

use crate::{
    application::activity::{
        activity_definition_repository::{
            ActivityDefinitionQuery, ActivityDefinitionRepository, CreateActivityDefinition,
            UpdateActivityDefinition,
        },
        activity_session_query_repository::{
            ActivitySessionDetail, ActivitySessionHistoryQuery, ActivitySessionQueryRepository,
            ActivitySessionSummary,
        },
        errors::ApplicationError,
        process_activity_events_request::ProcessActivityEventsRequest,
        process_activity_events_response::ProcessActivityEventsResponse,
        process_activity_events_use_case::ProcessActivityEventsUseCase,
    },
    application::onboarding_repository::OnboardingRepository,
    domain::activity::activity_definition::ActivityDefinition,
    domain::{activity::repository_error::RepositoryError, onboarding::TeacherOnboarding},
    infrastructure::persistence::postgres::{
        activity_definition_repository::SqlxActivityDefinitionRepository,
        activity_event_repository::SqlxActivityEventRepository,
        activity_session_query_repository::SqlxActivitySessionQueryRepository,
        activity_session_repository::SqlxActivitySessionRepository,
        onboarding_repository::SqlxOnboardingRepository,
    },
};

pub struct PersistenceService {
    pool: PgPool,
}

impl PersistenceService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn begin_transaction(&self) -> Result<Transaction<'_, Postgres>, RepositoryError> {
        Ok(self.pool.begin().await?)
    }

    pub async fn process_activity_events(
        &self,
        request: ProcessActivityEventsRequest,
    ) -> Result<ProcessActivityEventsResponse, ApplicationError> {
        let transaction = Mutex::new(self.begin_transaction().await?);

        let result = {
            let mut session_repository = SqlxActivitySessionRepository::new(&transaction);
            let mut event_repository = SqlxActivityEventRepository::new(&transaction);

            let mut use_case =
                ProcessActivityEventsUseCase::new(&mut session_repository, &mut event_repository);

            use_case.execute(request).await
        };

        let transaction = transaction.into_inner();

        match result {
            Ok(response) => {
                transaction.commit().await.map_err(RepositoryError::from)?;
                Ok(response)
            }
            Err(error) => {
                transaction
                    .rollback()
                    .await
                    .map_err(RepositoryError::from)?;
                Err(error)
            }
        }
    }

    pub async fn list_activity_sessions(
        &self,
        query: &ActivitySessionHistoryQuery,
    ) -> Result<Vec<ActivitySessionSummary>, RepositoryError> {
        SqlxActivitySessionQueryRepository::new(self.pool.clone())
            .list(query)
            .await
    }

    pub async fn find_active_activity_session(
        &self,
        teacher_id: uuid::Uuid,
    ) -> Result<Option<ActivitySessionSummary>, RepositoryError> {
        SqlxActivitySessionQueryRepository::new(self.pool.clone())
            .find_active_by_teacher(teacher_id)
            .await
    }

    pub async fn find_activity_session_detail(
        &self,
        session_id: uuid::Uuid,
    ) -> Result<Option<ActivitySessionDetail>, RepositoryError> {
        SqlxActivitySessionQueryRepository::new(self.pool.clone())
            .find_detail(session_id)
            .await
    }

    pub async fn list_activity_definitions(
        &self,
        query: &ActivityDefinitionQuery,
    ) -> Result<Vec<ActivityDefinition>, RepositoryError> {
        SqlxActivityDefinitionRepository::new(self.pool.clone())
            .list(query)
            .await
    }

    pub async fn find_activity_definition(
        &self,
        id: uuid::Uuid,
    ) -> Result<Option<ActivityDefinition>, RepositoryError> {
        SqlxActivityDefinitionRepository::new(self.pool.clone())
            .find_by_id(id)
            .await
    }

    pub async fn create_activity_definition(
        &self,
        command: &CreateActivityDefinition,
    ) -> Result<ActivityDefinition, RepositoryError> {
        SqlxActivityDefinitionRepository::new(self.pool.clone())
            .create(command)
            .await
    }

    pub async fn update_activity_definition(
        &self,
        id: uuid::Uuid,
        command: &UpdateActivityDefinition,
    ) -> Result<ActivityDefinition, RepositoryError> {
        SqlxActivityDefinitionRepository::new(self.pool.clone())
            .update(id, command)
            .await
    }

    pub async fn set_activity_definition_active(
        &self,
        id: uuid::Uuid,
        active: bool,
    ) -> Result<ActivityDefinition, RepositoryError> {
        SqlxActivityDefinitionRepository::new(self.pool.clone())
            .set_active(id, active)
            .await
    }

    pub async fn delete_activity_definition(&self, id: uuid::Uuid) -> Result<(), RepositoryError> {
        SqlxActivityDefinitionRepository::new(self.pool.clone())
            .delete(id)
            .await
    }

    pub async fn get_or_create_teacher_onboarding(
        &self,
        teacher_id: uuid::Uuid,
    ) -> Result<TeacherOnboarding, RepositoryError> {
        SqlxOnboardingRepository::new(self.pool.clone())
            .get_or_create(teacher_id)
            .await
    }

    pub async fn complete_teacher_onboarding(
        &self,
        teacher_id: uuid::Uuid,
    ) -> Result<TeacherOnboarding, RepositoryError> {
        SqlxOnboardingRepository::new(self.pool.clone())
            .complete(teacher_id)
            .await
    }
}
