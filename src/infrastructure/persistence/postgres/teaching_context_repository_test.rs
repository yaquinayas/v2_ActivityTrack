use chrono::{Duration, Utc};
use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    application::academic::{
        academic_period_repository::{AcademicPeriodRepository, CreateAcademicPeriod},
        academic_period_type_repository::{AcademicPeriodTypeRepository, CreateAcademicPeriodType},
        course_repository::{CourseRepository, CreateCourse},
        group_repository::{CreateGroup, GroupRepository},
        teaching_context_repository::{
            CreateTeachingContext, TeachingContextQuery, TeachingContextRepository,
        },
    },
    domain::activity::repository_error::RepositoryError,
    infrastructure::persistence::postgres::{
        academic_period_repository::SqlxAcademicPeriodRepository,
        academic_period_type_repository::SqlxAcademicPeriodTypeRepository,
        course_repository::SqlxCourseRepository, group_repository::SqlxGroupRepository,
        teaching_context_repository::SqlxTeachingContextRepository,
    },
};

async fn test_pool() -> PgPool {
    dotenvy::dotenv().ok();
    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to the PostgreSQL test database")
}

#[tokio::test]
async fn teaching_context_repository_supports_assignment_filters_and_active_relations() {
    let pool = test_pool().await;
    let type_repository = SqlxAcademicPeriodTypeRepository::new(pool.clone());
    let period_repository = SqlxAcademicPeriodRepository::new(pool.clone());
    let course_repository = SqlxCourseRepository::new(pool.clone());
    let group_repository = SqlxGroupRepository::new(pool.clone());
    let repository = SqlxTeachingContextRepository::new(pool);
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let period_type = type_repository
        .create(&CreateAcademicPeriodType {
            code: format!("CONTEXT_TYPE_{unique}"),
            name: format!("Context type {unique}"),
        })
        .await
        .unwrap();
    let period = period_repository
        .create(&CreateAcademicPeriod {
            code: format!("CONTEXT_PERIOD_{unique}"),
            label: format!("Context period {unique}"),
            academic_period_type_id: period_type.id,
            start_date: Utc::now().date_naive() - Duration::days(1),
            end_date: Utc::now().date_naive() + Duration::days(1),
        })
        .await
        .unwrap();
    let course = course_repository
        .create(&CreateCourse {
            code: format!("CONTEXT_COURSE_{unique}"),
            name: format!("Context course {unique}"),
        })
        .await
        .unwrap();
    let group = group_repository
        .create(&CreateGroup {
            course_id: course.id,
            code: "A".to_string(),
            name: "Group A".to_string(),
        })
        .await
        .unwrap();
    let teacher_id = Uuid::new_v4();
    let command = CreateTeachingContext {
        teacher_id,
        academic_period_id: period.id,
        group_id: group.id,
    };

    let created = repository.create(&command).await.unwrap();
    assert!(created.active);
    assert_eq!(
        repository.create(&command).await,
        Err(RepositoryError::DuplicateKey)
    );

    let listed = repository
        .list(&TeachingContextQuery {
            teacher_id: Some(teacher_id),
            academic_period_id: Some(period.id),
            course_id: Some(course.id),
            group_id: Some(group.id),
            active: Some(true),
            limit: 20,
            offset: 0,
        })
        .await
        .unwrap();
    assert_eq!(listed.len(), 1);

    let current = repository
        .list_current_by_teacher(teacher_id)
        .await
        .unwrap();
    assert_eq!(current.len(), 1);
    assert_eq!(current[0].id, created.id);
    assert_eq!(current[0].period.id, period.id);
    assert_eq!(current[0].course.id, course.id);
    assert_eq!(current[0].group.id, group.id);
    assert!(
        repository
            .list_current_by_teacher(Uuid::new_v4())
            .await
            .unwrap()
            .is_empty()
    );

    repository.set_active(created.id, false).await.unwrap();
    assert!(
        repository
            .list_current_by_teacher(teacher_id)
            .await
            .unwrap()
            .is_empty()
    );
    group_repository.set_active(group.id, false).await.unwrap();
    assert_eq!(
        repository.set_active(created.id, true).await,
        Err(RepositoryError::InactiveReference)
    );
    assert_eq!(
        group_repository.delete(group.id).await,
        Err(RepositoryError::EntityInUse)
    );

    repository.delete(created.id).await.unwrap();
    group_repository.delete(group.id).await.unwrap();
    course_repository.delete(course.id).await.unwrap();
    period_repository.delete(period.id).await.unwrap();
    type_repository.delete(period_type.id).await.unwrap();
}
