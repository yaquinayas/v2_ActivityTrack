use sqlx::{PgPool, Postgres, Transaction};
use tokio::sync::Mutex;

use crate::domain::activity::activity_event::{ActivityEvent, ActivityEventPayload};
use crate::{
    application::academic::{
        academic_period_repository::{
            AcademicPeriodQuery, AcademicPeriodRepository, CreateAcademicPeriod,
            UpdateAcademicPeriod,
        },
        academic_period_type_repository::{
            AcademicPeriodTypeQuery, AcademicPeriodTypeRepository, CreateAcademicPeriodType,
            UpdateAcademicPeriodType,
        },
        activity_availability_repository::{
            ActivityAvailabilityQuery, ActivityAvailabilityRepository, CreateActivityAvailability,
        },
        activity_catalog_entry_repository::{
            ActivityCatalogEntryDetail, ActivityCatalogEntryQuery, ActivityCatalogEntryRepository,
            CreateActivityCatalogEntry,
        },
        activity_category_repository::{
            ActivityCategoryQuery, ActivityCategoryRepository, CreateActivityCategory,
            UpdateActivityCategory,
        },
        course_repository::{CourseQuery, CourseRepository, CreateCourse, UpdateCourse},
        group_repository::{CreateGroup, GroupQuery, GroupRepository, UpdateGroup},
        pedagogical_model_repository::{
            CreatePedagogicalModel, PedagogicalModelQuery, PedagogicalModelRepository,
            UpdatePedagogicalModel,
        },
        teaching_context_repository::{
            CreateTeachingContext, CurrentTeachingContext, TeachingContextQuery,
            TeachingContextRepository,
        },
    },
    application::activity::{
        activity_definition_repository::{
            ActivityDefinitionQuery, ActivityDefinitionRepository, ContextualActivityDefinition,
            ContextualActivityDefinitionQuery, CreateClassifiedActivityDefinition,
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
    application::activity_suggestion_repository::{
        ActivitySuggestionQuery, ActivitySuggestionRepository, CreateActivitySuggestion,
        ReviewActivitySuggestion, UpdateActivitySuggestion,
    },
    application::onboarding_repository::OnboardingRepository,
    application::teacher_repository::TeacherRepository,
    domain::{
        academic::academic_period::AcademicPeriod,
        academic::academic_period_type::AcademicPeriodType,
        academic::activity_availability::ActivityAvailability,
        academic::activity_category::ActivityCategory, academic::course::Course,
        academic::group::Group, academic::pedagogical_model::PedagogicalModel,
        academic::teaching_context::TeachingContext,
        activity::activity_definition::ActivityDefinition,
    },
    domain::{
        activity::repository_error::RepositoryError, activity_suggestion::ActivitySuggestion,
        onboarding::TeacherOnboarding, teacher::Teacher,
    },
    infrastructure::persistence::postgres::{
        academic_period_repository::SqlxAcademicPeriodRepository,
        academic_period_type_repository::SqlxAcademicPeriodTypeRepository,
        activity_availability_repository::SqlxActivityAvailabilityRepository,
        activity_catalog_entry_repository::SqlxActivityCatalogEntryRepository,
        activity_category_repository::SqlxActivityCategoryRepository,
        activity_definition_repository::SqlxActivityDefinitionRepository,
        activity_event_repository::SqlxActivityEventRepository,
        activity_session_query_repository::SqlxActivitySessionQueryRepository,
        activity_session_repository::SqlxActivitySessionRepository,
        activity_suggestion_repository::SqlxActivitySuggestionRepository,
        course_repository::SqlxCourseRepository, group_repository::SqlxGroupRepository,
        onboarding_repository::SqlxOnboardingRepository,
        pedagogical_model_repository::SqlxPedagogicalModelRepository,
        teacher_repository::SqlxTeacherRepository,
        teaching_context_repository::SqlxTeachingContextRepository,
    },
};

pub struct PersistenceService {
    pool: PgPool,
}

fn map_classified_activity_write_error(error: sqlx::Error) -> RepositoryError {
    match &error {
        sqlx::Error::Database(database_error)
            if database_error.code().as_deref() == Some("23505") =>
        {
            RepositoryError::DuplicateKey
        }
        sqlx::Error::Database(database_error)
            if database_error.code().as_deref() == Some("23503") =>
        {
            RepositoryError::NotFound
        }
        _ => RepositoryError::DatabaseError(error.to_string()),
    }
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

        Self::validate_tracking_request(&transaction, &request).await?;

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

    async fn validate_tracking_request(
        transaction: &Mutex<Transaction<'_, Postgres>>,
        request: &ProcessActivityEventsRequest,
    ) -> Result<(), RepositoryError> {
        let mut transaction = transaction.lock().await;

        for event in &request.events {
            let already_persisted: bool =
                sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM activity_events WHERE id = $1)")
                    .bind(event.metadata.id)
                    .fetch_one(&mut **transaction)
                    .await?;
            if already_persisted {
                continue;
            }

            if let ActivityEventPayload::SessionStarted {
                teaching_context_id,
                ..
            } = event.payload
            {
                let valid: bool = sqlx::query_scalar(
                    r#"
                    SELECT EXISTS (
                        SELECT 1
                        FROM teaching_contexts AS context
                        INNER JOIN academic_periods AS period
                            ON period.id = context.academic_period_id
                        INNER JOIN groups AS group_record ON group_record.id = context.group_id
                        INNER JOIN courses AS course ON course.id = group_record.course_id
                        WHERE context.id = $1
                          AND context.teacher_id = $2
                          AND $3::timestamptz >= period.start_date::timestamptz
                          AND $3::timestamptz < (period.end_date + 1)::timestamptz
                    )
                    "#,
                )
                .bind(teaching_context_id)
                .bind(request.teacher_id)
                .bind(event.occurred_at())
                .fetch_one(&mut **transaction)
                .await?;
                if !valid {
                    return Err(RepositoryError::NotFound);
                }
            }
        }

        for event in &request.events {
            let activity_id = match event.payload {
                ActivityEventPayload::ActivityStarted {
                    activity_definition_id,
                    ..
                }
                | ActivityEventPayload::ActivityEdited {
                    activity_definition_id,
                    ..
                } => activity_definition_id,
                _ => continue,
            };
            let already_persisted: bool =
                sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM activity_events WHERE id = $1)")
                    .bind(event.metadata.id)
                    .fetch_one(&mut **transaction)
                    .await?;
            if already_persisted {
                continue;
            }

            let context_id = Self::event_context_id(
                &mut transaction,
                request.teacher_id,
                &request.events,
                event,
            )
            .await?;
            let available: bool = sqlx::query_scalar(
                r#"
                SELECT EXISTS (
                    SELECT 1
                    FROM teaching_contexts AS context
                    INNER JOIN activity_availabilities AS availability
                        ON availability.academic_period_id = context.academic_period_id
                       AND availability.group_id = context.group_id
                    INNER JOIN activity_definitions AS activity
                        ON activity.id = availability.activity_id
                    INNER JOIN activity_catalog_entries AS entry
                        ON entry.activity_id = activity.id
                    INNER JOIN activity_categories AS category
                        ON category.id = entry.category_id AND category.model_id = entry.model_id
                    INNER JOIN pedagogical_models AS model ON model.id = entry.model_id
                    WHERE context.id = $1 AND activity.id = $2
                )
                "#,
            )
            .bind(context_id)
            .bind(activity_id)
            .fetch_one(&mut **transaction)
            .await?;
            if !available {
                return Err(RepositoryError::NotFound);
            }
        }
        Ok(())
    }

    async fn event_context_id(
        transaction: &mut tokio::sync::MutexGuard<'_, Transaction<'_, Postgres>>,
        teacher_id: uuid::Uuid,
        events: &[ActivityEvent],
        event: &ActivityEvent,
    ) -> Result<uuid::Uuid, RepositoryError> {
        if let Some(context_id) = events.iter().find_map(|candidate| {
            if candidate.session_id != event.session_id {
                return None;
            }
            match candidate.payload {
                ActivityEventPayload::SessionStarted {
                    teaching_context_id,
                    ..
                } => Some(teaching_context_id),
                _ => None,
            }
        }) {
            return Ok(context_id);
        }

        sqlx::query_scalar(
            "SELECT teaching_context_id FROM activity_sessions WHERE id = $1 AND teacher_id = $2",
        )
        .bind(event.session_id)
        .bind(teacher_id)
        .fetch_optional(&mut ***transaction)
        .await?
        .ok_or(RepositoryError::NotFound)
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

    pub async fn upsert_teacher(
        &self,
        id: uuid::Uuid,
        email: &str,
    ) -> Result<Teacher, RepositoryError> {
        SqlxTeacherRepository::new(self.pool.clone())
            .upsert(id, email)
            .await
    }

    pub async fn list_teachers(&self) -> Result<Vec<Teacher>, RepositoryError> {
        SqlxTeacherRepository::new(self.pool.clone()).list().await
    }

    pub async fn list_academic_period_types(
        &self,
        query: &AcademicPeriodTypeQuery,
    ) -> Result<Vec<AcademicPeriodType>, RepositoryError> {
        SqlxAcademicPeriodTypeRepository::new(self.pool.clone())
            .list(query)
            .await
    }

    pub async fn find_academic_period_type(
        &self,
        id: uuid::Uuid,
    ) -> Result<Option<AcademicPeriodType>, RepositoryError> {
        SqlxAcademicPeriodTypeRepository::new(self.pool.clone())
            .find_by_id(id)
            .await
    }

    pub async fn create_academic_period_type(
        &self,
        command: &CreateAcademicPeriodType,
    ) -> Result<AcademicPeriodType, RepositoryError> {
        SqlxAcademicPeriodTypeRepository::new(self.pool.clone())
            .create(command)
            .await
    }

    pub async fn update_academic_period_type(
        &self,
        id: uuid::Uuid,
        command: &UpdateAcademicPeriodType,
    ) -> Result<AcademicPeriodType, RepositoryError> {
        SqlxAcademicPeriodTypeRepository::new(self.pool.clone())
            .update(id, command)
            .await
    }

    pub async fn set_academic_period_type_active(
        &self,
        id: uuid::Uuid,
        active: bool,
    ) -> Result<AcademicPeriodType, RepositoryError> {
        SqlxAcademicPeriodTypeRepository::new(self.pool.clone())
            .set_active(id, active)
            .await
    }

    pub async fn delete_academic_period_type(&self, id: uuid::Uuid) -> Result<(), RepositoryError> {
        SqlxAcademicPeriodTypeRepository::new(self.pool.clone())
            .delete(id)
            .await
    }

    pub async fn list_academic_periods(
        &self,
        query: &AcademicPeriodQuery,
    ) -> Result<Vec<AcademicPeriod>, RepositoryError> {
        SqlxAcademicPeriodRepository::new(self.pool.clone())
            .list(query)
            .await
    }

    pub async fn find_academic_period(
        &self,
        id: uuid::Uuid,
    ) -> Result<Option<AcademicPeriod>, RepositoryError> {
        SqlxAcademicPeriodRepository::new(self.pool.clone())
            .find_by_id(id)
            .await
    }

    pub async fn create_academic_period(
        &self,
        command: &CreateAcademicPeriod,
    ) -> Result<AcademicPeriod, RepositoryError> {
        SqlxAcademicPeriodRepository::new(self.pool.clone())
            .create(command)
            .await
    }

    pub async fn update_academic_period(
        &self,
        id: uuid::Uuid,
        command: &UpdateAcademicPeriod,
    ) -> Result<AcademicPeriod, RepositoryError> {
        SqlxAcademicPeriodRepository::new(self.pool.clone())
            .update(id, command)
            .await
    }

    pub async fn set_academic_period_active(
        &self,
        id: uuid::Uuid,
        active: bool,
    ) -> Result<AcademicPeriod, RepositoryError> {
        SqlxAcademicPeriodRepository::new(self.pool.clone())
            .set_active(id, active)
            .await
    }

    pub async fn delete_academic_period(&self, id: uuid::Uuid) -> Result<(), RepositoryError> {
        SqlxAcademicPeriodRepository::new(self.pool.clone())
            .delete(id)
            .await
    }

    pub async fn list_courses(&self, query: &CourseQuery) -> Result<Vec<Course>, RepositoryError> {
        SqlxCourseRepository::new(self.pool.clone())
            .list(query)
            .await
    }

    pub async fn find_course(&self, id: uuid::Uuid) -> Result<Option<Course>, RepositoryError> {
        SqlxCourseRepository::new(self.pool.clone())
            .find_by_id(id)
            .await
    }

    pub async fn create_course(&self, command: &CreateCourse) -> Result<Course, RepositoryError> {
        SqlxCourseRepository::new(self.pool.clone())
            .create(command)
            .await
    }

    pub async fn update_course(
        &self,
        id: uuid::Uuid,
        command: &UpdateCourse,
    ) -> Result<Course, RepositoryError> {
        SqlxCourseRepository::new(self.pool.clone())
            .update(id, command)
            .await
    }

    pub async fn set_course_active(
        &self,
        id: uuid::Uuid,
        active: bool,
    ) -> Result<Course, RepositoryError> {
        SqlxCourseRepository::new(self.pool.clone())
            .set_active(id, active)
            .await
    }

    pub async fn delete_course(&self, id: uuid::Uuid) -> Result<(), RepositoryError> {
        SqlxCourseRepository::new(self.pool.clone())
            .delete(id)
            .await
    }

    pub async fn list_groups(&self, query: &GroupQuery) -> Result<Vec<Group>, RepositoryError> {
        SqlxGroupRepository::new(self.pool.clone())
            .list(query)
            .await
    }

    pub async fn find_group(&self, id: uuid::Uuid) -> Result<Option<Group>, RepositoryError> {
        SqlxGroupRepository::new(self.pool.clone())
            .find_by_id(id)
            .await
    }

    pub async fn create_group(&self, command: &CreateGroup) -> Result<Group, RepositoryError> {
        SqlxGroupRepository::new(self.pool.clone())
            .create(command)
            .await
    }

    pub async fn update_group(
        &self,
        id: uuid::Uuid,
        command: &UpdateGroup,
    ) -> Result<Group, RepositoryError> {
        SqlxGroupRepository::new(self.pool.clone())
            .update(id, command)
            .await
    }

    pub async fn set_group_active(
        &self,
        id: uuid::Uuid,
        active: bool,
    ) -> Result<Group, RepositoryError> {
        SqlxGroupRepository::new(self.pool.clone())
            .set_active(id, active)
            .await
    }

    pub async fn delete_group(&self, id: uuid::Uuid) -> Result<(), RepositoryError> {
        SqlxGroupRepository::new(self.pool.clone()).delete(id).await
    }

    pub async fn list_activity_catalog_entries(
        &self,
        query: &ActivityCatalogEntryQuery,
    ) -> Result<Vec<ActivityCatalogEntryDetail>, RepositoryError> {
        SqlxActivityCatalogEntryRepository::new(self.pool.clone())
            .list(query)
            .await
    }

    pub async fn find_activity_catalog_entry(
        &self,
        id: uuid::Uuid,
        effective_only: bool,
    ) -> Result<Option<ActivityCatalogEntryDetail>, RepositoryError> {
        SqlxActivityCatalogEntryRepository::new(self.pool.clone())
            .find_by_id(id, effective_only)
            .await
    }

    pub async fn create_activity_catalog_entry(
        &self,
        command: &CreateActivityCatalogEntry,
    ) -> Result<ActivityCatalogEntryDetail, RepositoryError> {
        SqlxActivityCatalogEntryRepository::new(self.pool.clone())
            .create(command)
            .await
    }

    pub async fn set_activity_catalog_entry_active(
        &self,
        id: uuid::Uuid,
        active: bool,
    ) -> Result<ActivityCatalogEntryDetail, RepositoryError> {
        SqlxActivityCatalogEntryRepository::new(self.pool.clone())
            .set_active(id, active)
            .await
    }

    pub async fn delete_activity_catalog_entry(
        &self,
        id: uuid::Uuid,
    ) -> Result<(), RepositoryError> {
        SqlxActivityCatalogEntryRepository::new(self.pool.clone())
            .delete(id)
            .await
    }

    pub async fn list_activity_availabilities(
        &self,
        query: &ActivityAvailabilityQuery,
    ) -> Result<Vec<ActivityAvailability>, RepositoryError> {
        SqlxActivityAvailabilityRepository::new(self.pool.clone())
            .list(query)
            .await
    }

    pub async fn find_activity_availability(
        &self,
        id: uuid::Uuid,
    ) -> Result<Option<ActivityAvailability>, RepositoryError> {
        SqlxActivityAvailabilityRepository::new(self.pool.clone())
            .find_by_id(id)
            .await
    }

    pub async fn create_activity_availability(
        &self,
        command: &CreateActivityAvailability,
    ) -> Result<ActivityAvailability, RepositoryError> {
        SqlxActivityAvailabilityRepository::new(self.pool.clone())
            .create(command)
            .await
    }

    pub async fn set_activity_availability_active(
        &self,
        id: uuid::Uuid,
        active: bool,
    ) -> Result<ActivityAvailability, RepositoryError> {
        SqlxActivityAvailabilityRepository::new(self.pool.clone())
            .set_active(id, active)
            .await
    }

    pub async fn delete_activity_availability(
        &self,
        id: uuid::Uuid,
    ) -> Result<(), RepositoryError> {
        SqlxActivityAvailabilityRepository::new(self.pool.clone())
            .delete(id)
            .await
    }

    pub async fn list_activity_categories(
        &self,
        query: &ActivityCategoryQuery,
    ) -> Result<Vec<ActivityCategory>, RepositoryError> {
        SqlxActivityCategoryRepository::new(self.pool.clone())
            .list(query)
            .await
    }

    pub async fn find_activity_category(
        &self,
        id: uuid::Uuid,
        effective_only: bool,
    ) -> Result<Option<ActivityCategory>, RepositoryError> {
        SqlxActivityCategoryRepository::new(self.pool.clone())
            .find_by_id(id, effective_only)
            .await
    }

    pub async fn create_activity_category(
        &self,
        command: &CreateActivityCategory,
    ) -> Result<ActivityCategory, RepositoryError> {
        SqlxActivityCategoryRepository::new(self.pool.clone())
            .create(command)
            .await
    }

    pub async fn update_activity_category(
        &self,
        id: uuid::Uuid,
        command: &UpdateActivityCategory,
    ) -> Result<ActivityCategory, RepositoryError> {
        SqlxActivityCategoryRepository::new(self.pool.clone())
            .update(id, command)
            .await
    }

    pub async fn set_activity_category_active(
        &self,
        id: uuid::Uuid,
        active: bool,
    ) -> Result<ActivityCategory, RepositoryError> {
        SqlxActivityCategoryRepository::new(self.pool.clone())
            .set_active(id, active)
            .await
    }

    pub async fn delete_activity_category(&self, id: uuid::Uuid) -> Result<(), RepositoryError> {
        SqlxActivityCategoryRepository::new(self.pool.clone())
            .delete(id)
            .await
    }

    pub async fn list_pedagogical_models(
        &self,
        query: &PedagogicalModelQuery,
    ) -> Result<Vec<PedagogicalModel>, RepositoryError> {
        SqlxPedagogicalModelRepository::new(self.pool.clone())
            .list(query)
            .await
    }

    pub async fn find_pedagogical_model(
        &self,
        id: uuid::Uuid,
    ) -> Result<Option<PedagogicalModel>, RepositoryError> {
        SqlxPedagogicalModelRepository::new(self.pool.clone())
            .find_by_id(id)
            .await
    }

    pub async fn create_pedagogical_model(
        &self,
        command: &CreatePedagogicalModel,
    ) -> Result<PedagogicalModel, RepositoryError> {
        SqlxPedagogicalModelRepository::new(self.pool.clone())
            .create(command)
            .await
    }

    pub async fn update_pedagogical_model(
        &self,
        id: uuid::Uuid,
        command: &UpdatePedagogicalModel,
    ) -> Result<PedagogicalModel, RepositoryError> {
        SqlxPedagogicalModelRepository::new(self.pool.clone())
            .update(id, command)
            .await
    }

    pub async fn set_pedagogical_model_active(
        &self,
        id: uuid::Uuid,
        active: bool,
    ) -> Result<PedagogicalModel, RepositoryError> {
        SqlxPedagogicalModelRepository::new(self.pool.clone())
            .set_active(id, active)
            .await
    }

    pub async fn delete_pedagogical_model(&self, id: uuid::Uuid) -> Result<(), RepositoryError> {
        SqlxPedagogicalModelRepository::new(self.pool.clone())
            .delete(id)
            .await
    }

    pub async fn list_teaching_contexts(
        &self,
        query: &TeachingContextQuery,
    ) -> Result<Vec<TeachingContext>, RepositoryError> {
        SqlxTeachingContextRepository::new(self.pool.clone())
            .list(query)
            .await
    }

    pub async fn find_teaching_context(
        &self,
        id: uuid::Uuid,
    ) -> Result<Option<TeachingContext>, RepositoryError> {
        SqlxTeachingContextRepository::new(self.pool.clone())
            .find_by_id(id)
            .await
    }

    pub async fn list_current_teaching_contexts(
        &self,
        teacher_id: uuid::Uuid,
    ) -> Result<Vec<CurrentTeachingContext>, RepositoryError> {
        SqlxTeachingContextRepository::new(self.pool.clone())
            .list_current_by_teacher(teacher_id)
            .await
    }

    pub async fn create_teaching_context(
        &self,
        command: &CreateTeachingContext,
    ) -> Result<TeachingContext, RepositoryError> {
        SqlxTeachingContextRepository::new(self.pool.clone())
            .create(command)
            .await
    }

    pub async fn set_teaching_context_active(
        &self,
        id: uuid::Uuid,
        active: bool,
    ) -> Result<TeachingContext, RepositoryError> {
        SqlxTeachingContextRepository::new(self.pool.clone())
            .set_active(id, active)
            .await
    }

    pub async fn delete_teaching_context(&self, id: uuid::Uuid) -> Result<(), RepositoryError> {
        SqlxTeachingContextRepository::new(self.pool.clone())
            .delete(id)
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

    pub async fn list_contextual_activity_definitions(
        &self,
        query: &ContextualActivityDefinitionQuery,
    ) -> Result<Vec<ContextualActivityDefinition>, RepositoryError> {
        SqlxActivityDefinitionRepository::new(self.pool.clone())
            .list_contextual(query)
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
        command: &CreateClassifiedActivityDefinition,
    ) -> Result<ActivityDefinition, RepositoryError> {
        let mut transaction = self.pool.begin().await?;
        let relation = sqlx::query_as::<_, (uuid::Uuid, bool, bool)>(
            r#"
            SELECT category.model_id, category.active, model.active
            FROM activity_categories AS category
            INNER JOIN pedagogical_models AS model ON model.id = category.model_id
            WHERE category.id = $1
            "#,
        )
        .bind(command.category_id)
        .fetch_optional(&mut *transaction)
        .await?;
        let (model_id, category_active, model_active) =
            relation.ok_or(RepositoryError::NotFound)?;
        if !category_active || !model_active {
            return Err(RepositoryError::InactiveReference);
        }

        let row = sqlx::query_as::<
            _,
            (
                uuid::Uuid,
                String,
                String,
                Option<String>,
                bool,
                chrono::DateTime<chrono::Utc>,
                chrono::DateTime<chrono::Utc>,
            ),
        >(
            r#"
            INSERT INTO activity_definitions (code, name, description)
            VALUES ($1, $2, $3)
            RETURNING id, code, name, description, active, created_at, updated_at
            "#,
        )
        .bind(&command.code)
        .bind(&command.name)
        .bind(&command.description)
        .fetch_one(&mut *transaction)
        .await
        .map_err(map_classified_activity_write_error)?;

        sqlx::query(
            r#"
            INSERT INTO activity_catalog_entries (activity_id, model_id, category_id)
            VALUES ($1, $2, $3)
            "#,
        )
        .bind(row.0)
        .bind(model_id)
        .bind(command.category_id)
        .execute(&mut *transaction)
        .await
        .map_err(map_classified_activity_write_error)?;
        transaction.commit().await?;

        Ok(ActivityDefinition {
            id: row.0,
            code: row.1,
            name: row.2,
            description: row.3,
            active: row.4,
            created_at: row.5,
            updated_at: row.6,
        })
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

    pub async fn create_activity_suggestion(
        &self,
        command: &CreateActivitySuggestion,
    ) -> Result<ActivitySuggestion, RepositoryError> {
        SqlxActivitySuggestionRepository::new(self.pool.clone())
            .create(command)
            .await
    }

    pub async fn list_activity_suggestions(
        &self,
        query: &ActivitySuggestionQuery,
    ) -> Result<Vec<ActivitySuggestion>, RepositoryError> {
        SqlxActivitySuggestionRepository::new(self.pool.clone())
            .list(query)
            .await
    }

    pub async fn find_activity_suggestion(
        &self,
        id: uuid::Uuid,
    ) -> Result<Option<ActivitySuggestion>, RepositoryError> {
        SqlxActivitySuggestionRepository::new(self.pool.clone())
            .find_by_id(id)
            .await
    }

    pub async fn update_activity_suggestion(
        &self,
        id: uuid::Uuid,
        teacher_id: uuid::Uuid,
        command: &UpdateActivitySuggestion,
    ) -> Result<ActivitySuggestion, RepositoryError> {
        SqlxActivitySuggestionRepository::new(self.pool.clone())
            .update_pending(id, teacher_id, command)
            .await
    }

    pub async fn remove_activity_suggestion(
        &self,
        id: uuid::Uuid,
        teacher_id: uuid::Uuid,
    ) -> Result<(), RepositoryError> {
        SqlxActivitySuggestionRepository::new(self.pool.clone())
            .remove_by_teacher(id, teacher_id)
            .await
    }

    pub async fn review_activity_suggestion(
        &self,
        id: uuid::Uuid,
        reviewed_by: uuid::Uuid,
        review: &ReviewActivitySuggestion,
    ) -> Result<ActivitySuggestion, RepositoryError> {
        SqlxActivitySuggestionRepository::new(self.pool.clone())
            .review_pending(id, reviewed_by, review)
            .await
    }
}
