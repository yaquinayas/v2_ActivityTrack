use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    application::academic::course_repository::{
        CourseQuery, CourseRepository, CreateCourse, UpdateCourse,
    },
    domain::activity::repository_error::RepositoryError,
    infrastructure::persistence::postgres::course_repository::SqlxCourseRepository,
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
async fn course_repository_supports_crud_filters_and_case_insensitive_code() {
    let repository = SqlxCourseRepository::new(test_pool().await);
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let code = format!("COURSE_{unique}");
    let created = repository
        .create(&CreateCourse {
            code: code.clone(),
            name: format!("Course {unique}"),
        })
        .await
        .unwrap();
    assert!(created.active);

    assert_eq!(
        repository
            .create(&CreateCourse {
                code: code.to_lowercase(),
                name: "Duplicate".to_string(),
            })
            .await,
        Err(RepositoryError::DuplicateKey)
    );

    let listed = repository
        .list(&CourseQuery {
            active: Some(true),
            search: Some(unique.clone()),
            limit: 20,
            offset: 0,
        })
        .await
        .unwrap();
    assert!(listed.iter().any(|course| course.id == created.id));

    let updated = repository
        .update(
            created.id,
            &UpdateCourse {
                code: code.clone(),
                name: format!("Updated {unique}"),
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.name, format!("Updated {unique}"));
    assert!(
        !repository
            .set_active(created.id, false)
            .await
            .unwrap()
            .active
    );

    repository.delete(created.id).await.unwrap();
    assert!(repository.find_by_id(created.id).await.unwrap().is_none());
}
