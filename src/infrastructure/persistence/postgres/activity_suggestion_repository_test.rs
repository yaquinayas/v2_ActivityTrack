use chrono::Utc;
use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    application::activity_suggestion_repository::{
        ActivitySuggestionRepository, CreateActivitySuggestion, ReviewActivitySuggestion,
        UpdateActivitySuggestion,
    },
    domain::{
        activity::repository_error::RepositoryError, activity_suggestion::ActivitySuggestionStatus,
    },
    infrastructure::persistence::postgres::activity_suggestion_repository::SqlxActivitySuggestionRepository,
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

async fn create_pending(
    repository: &SqlxActivitySuggestionRepository,
    teacher_id: Uuid,
) -> crate::domain::activity_suggestion::ActivitySuggestion {
    repository
        .create(&CreateActivitySuggestion {
            teacher_id,
            proposed_name: "Suggested activity".to_string(),
            proposed_description: Some("Description".to_string()),
        })
        .await
        .unwrap()
}

#[tokio::test]
async fn suggestion_repository_updates_and_physically_deletes_pending() {
    let pool = test_pool().await;
    let repository = SqlxActivitySuggestionRepository::new(pool);
    let teacher_id = Uuid::new_v4();
    let suggestion = create_pending(&repository, teacher_id).await;

    let updated = repository
        .update_pending(
            suggestion.id,
            teacher_id,
            &UpdateActivitySuggestion {
                proposed_name: "Updated suggestion".to_string(),
                proposed_description: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.proposed_name, "Updated suggestion");

    repository
        .remove_by_teacher(suggestion.id, teacher_id)
        .await
        .unwrap();
    assert!(
        repository
            .find_by_id(suggestion.id)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn suggestion_approval_and_cancellation_delete_unused_definition_atomically() {
    let pool = test_pool().await;
    let repository = SqlxActivitySuggestionRepository::new(pool.clone());
    let teacher_id = Uuid::new_v4();
    let reviewer_id = Uuid::new_v4();
    let suggestion = create_pending(&repository, teacher_id).await;
    let code = format!("SUGGESTION_{}", Uuid::new_v4().simple()).to_uppercase();

    let approved = repository
        .review_pending(
            suggestion.id,
            reviewer_id,
            &ReviewActivitySuggestion::Approve {
                review_comment: "Approved".to_string(),
                code,
                name: "Approved activity".to_string(),
                description: None,
            },
        )
        .await
        .unwrap();
    let definition_id = approved.created_activity_definition_id.unwrap();
    assert_eq!(approved.status, ActivitySuggestionStatus::Approved);

    repository
        .remove_by_teacher(suggestion.id, teacher_id)
        .await
        .unwrap();
    let cancelled = repository.find_by_id(suggestion.id).await.unwrap().unwrap();
    assert_eq!(cancelled.status, ActivitySuggestionStatus::Cancelled);
    assert_eq!(cancelled.created_activity_definition_id, None);
    let definition_exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM activity_definitions WHERE id = $1)")
            .bind(definition_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!definition_exists);

    sqlx::query("DELETE FROM activity_suggestions WHERE id = $1")
        .bind(suggestion.id)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn suggestion_cancellation_rolls_back_when_definition_has_segments() {
    let pool = test_pool().await;
    let repository = SqlxActivitySuggestionRepository::new(pool.clone());
    let teacher_id = Uuid::new_v4();
    let suggestion = create_pending(&repository, teacher_id).await;
    let approved = repository
        .review_pending(
            suggestion.id,
            Uuid::new_v4(),
            &ReviewActivitySuggestion::Approve {
                review_comment: "Approved".to_string(),
                code: format!("USED_{}", Uuid::new_v4().simple()).to_uppercase(),
                name: "Used approved activity".to_string(),
                description: None,
            },
        )
        .await
        .unwrap();
    let definition_id = approved.created_activity_definition_id.unwrap();
    let session_id = Uuid::new_v4();
    let now = Utc::now();
    sqlx::query(
        r#"
        INSERT INTO activity_sessions
            (id, teacher_id, state, started_at, version, created_at, updated_at)
        VALUES ($1, $2, 'Started', $3, 1, $3, $3)
        "#,
    )
    .bind(session_id)
    .bind(teacher_id)
    .bind(now)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        r#"
        INSERT INTO activity_segments
            (id, session_id, activity_definition_id, started_at,
             version, created_at, updated_at)
        VALUES ($1, $2, $3, $4, 1, $4, $4)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(session_id)
    .bind(definition_id)
    .bind(now)
    .execute(&pool)
    .await
    .unwrap();

    let error = repository
        .remove_by_teacher(suggestion.id, teacher_id)
        .await
        .unwrap_err();
    assert_eq!(error, RepositoryError::EntityInUse);
    let unchanged = repository.find_by_id(suggestion.id).await.unwrap().unwrap();
    assert_eq!(unchanged.status, ActivitySuggestionStatus::Approved);
    assert_eq!(
        unchanged.created_activity_definition_id,
        Some(definition_id)
    );

    sqlx::query("DELETE FROM activity_sessions WHERE id = $1")
        .bind(session_id)
        .execute(&pool)
        .await
        .unwrap();
    repository
        .remove_by_teacher(suggestion.id, teacher_id)
        .await
        .unwrap();
    sqlx::query("DELETE FROM activity_suggestions WHERE id = $1")
        .bind(suggestion.id)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn duplicate_definition_code_rolls_back_suggestion_approval() {
    let pool = test_pool().await;
    let repository = SqlxActivitySuggestionRepository::new(pool.clone());
    let suggestion = create_pending(&repository, Uuid::new_v4()).await;
    let definition_id = Uuid::new_v4();
    let code = format!("DUPLICATE_{}", Uuid::new_v4().simple()).to_uppercase();
    sqlx::query("INSERT INTO activity_definitions (id, code, name) VALUES ($1, $2, 'Existing')")
        .bind(definition_id)
        .bind(&code)
        .execute(&pool)
        .await
        .unwrap();

    let error = repository
        .review_pending(
            suggestion.id,
            Uuid::new_v4(),
            &ReviewActivitySuggestion::Approve {
                review_comment: "Approved".to_string(),
                code,
                name: "Duplicate".to_string(),
                description: None,
            },
        )
        .await
        .unwrap_err();
    assert_eq!(error, RepositoryError::DuplicateKey);
    let unchanged = repository.find_by_id(suggestion.id).await.unwrap().unwrap();
    assert_eq!(unchanged.status, ActivitySuggestionStatus::Pending);

    sqlx::query("DELETE FROM activity_suggestions WHERE id = $1")
        .bind(suggestion.id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM activity_definitions WHERE id = $1")
        .bind(definition_id)
        .execute(&pool)
        .await
        .unwrap();
}
