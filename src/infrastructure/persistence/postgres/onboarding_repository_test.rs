use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    application::onboarding_repository::OnboardingRepository,
    domain::{activity::repository_error::RepositoryError, onboarding::OnboardingStatus},
    infrastructure::persistence::postgres::onboarding_repository::SqlxOnboardingRepository,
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
async fn onboarding_repository_creates_and_completes_idempotently() {
    let pool = test_pool().await;
    let repository = SqlxOnboardingRepository::new(pool.clone());
    let teacher_id = Uuid::new_v4();

    let pending = repository.get_or_create(teacher_id).await.unwrap();
    assert_eq!(pending.teacher_id, teacher_id);
    assert_eq!(pending.status, OnboardingStatus::Pending);
    assert_eq!(pending.completed_at, None);

    let existing = repository.get_or_create(teacher_id).await.unwrap();
    assert_eq!(existing.created_at, pending.created_at);

    let completed = repository.complete(teacher_id).await.unwrap();
    assert_eq!(completed.status, OnboardingStatus::Completed);
    assert!(completed.completed_at.is_some());

    let completed_again = repository.complete(teacher_id).await.unwrap();
    assert_eq!(completed_again.completed_at, completed.completed_at);
    assert_eq!(completed_again.updated_at, completed.updated_at);

    sqlx::query("DELETE FROM teacher_onboarding WHERE teacher_id = $1")
        .bind(teacher_id)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn onboarding_repository_rejects_completed_without_completion_date() {
    let pool = test_pool().await;
    let repository = SqlxOnboardingRepository::new(pool.clone());
    let teacher_id = Uuid::new_v4();

    sqlx::query(
        r#"
        INSERT INTO teacher_onboarding
            (teacher_id, initial_survey_status, completed_at)
        VALUES ($1, 'Completed', NULL)
        "#,
    )
    .bind(teacher_id)
    .execute(&pool)
    .await
    .unwrap();

    let error = repository.get_or_create(teacher_id).await.unwrap_err();
    assert!(matches!(error, RepositoryError::MappingError(_)));

    sqlx::query("DELETE FROM teacher_onboarding WHERE teacher_id = $1")
        .bind(teacher_id)
        .execute(&pool)
        .await
        .unwrap();
}
