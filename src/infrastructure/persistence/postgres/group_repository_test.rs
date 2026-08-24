use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    application::academic::{
        course_repository::{CourseRepository, CreateCourse},
        group_repository::{CreateGroup, GroupQuery, GroupRepository, UpdateGroup},
    },
    domain::activity::repository_error::RepositoryError,
    infrastructure::persistence::postgres::{
        course_repository::SqlxCourseRepository, group_repository::SqlxGroupRepository,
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
async fn group_repository_supports_course_scope_crud_and_active_course_validation() {
    let pool = test_pool().await;
    let course_repository = SqlxCourseRepository::new(pool.clone());
    let repository = SqlxGroupRepository::new(pool);
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let course = course_repository
        .create(&CreateCourse {
            code: format!("GROUP_COURSE_{unique}"),
            name: format!("Group course {unique}"),
        })
        .await
        .unwrap();

    let created = repository
        .create(&CreateGroup {
            course_id: course.id,
            code: "A".to_string(),
            name: "Group A".to_string(),
        })
        .await
        .unwrap();
    assert!(created.active);

    assert_eq!(
        repository
            .create(&CreateGroup {
                course_id: course.id,
                code: "a".to_string(),
                name: "Duplicate".to_string(),
            })
            .await,
        Err(RepositoryError::DuplicateKey)
    );

    let listed = repository
        .list(&GroupQuery {
            course_id: course.id,
            active: Some(true),
            search: Some("Group".to_string()),
            limit: 20,
            offset: 0,
        })
        .await
        .unwrap();
    assert_eq!(listed.len(), 1);

    let updated = repository
        .update(
            created.id,
            &UpdateGroup {
                code: "B".to_string(),
                name: "Group B".to_string(),
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.course_id, course.id);
    assert_eq!(updated.code, "B");

    repository.set_active(created.id, false).await.unwrap();
    course_repository
        .set_active(course.id, false)
        .await
        .unwrap();
    assert_eq!(
        repository.set_active(created.id, true).await,
        Err(RepositoryError::InactiveReference)
    );
    assert_eq!(
        course_repository.delete(course.id).await,
        Err(RepositoryError::EntityInUse)
    );

    repository.delete(created.id).await.unwrap();
    course_repository.delete(course.id).await.unwrap();
}
