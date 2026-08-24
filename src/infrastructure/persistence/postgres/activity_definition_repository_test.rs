use chrono::Utc;
use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    application::activity::activity_definition_repository::{
        ActivityDefinitionQuery, ActivityDefinitionRepository, CreateActivityDefinition,
        UpdateActivityDefinition,
    },
    domain::activity::repository_error::RepositoryError,
    infrastructure::persistence::postgres::activity_definition_repository::SqlxActivityDefinitionRepository,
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
async fn activity_definition_repository_supports_crud_filters_and_reference_conflict() {
    let pool = test_pool().await;
    let repository = SqlxActivityDefinitionRepository::new(pool.clone());
    let unique = Uuid::new_v4();
    let code = format!("TEST_{unique}").replace('-', "_").to_uppercase();

    let created = repository
        .create(&CreateActivityDefinition {
            code: code.clone(),
            name: "Repository query activity".to_string(),
            description: Some("Initial description".to_string()),
        })
        .await
        .unwrap();
    assert!(created.active);

    let duplicate = repository
        .create(&CreateActivityDefinition {
            code: code.clone(),
            name: "Duplicate".to_string(),
            description: None,
        })
        .await;
    assert_eq!(duplicate, Err(RepositoryError::DuplicateKey));

    let listed = repository
        .list(&ActivityDefinitionQuery {
            active: Some(true),
            search: Some("query activity".to_string()),
            limit: 20,
            offset: 0,
        })
        .await
        .unwrap();
    assert!(listed.iter().any(|definition| definition.id == created.id));

    let updated = repository
        .update(
            created.id,
            &UpdateActivityDefinition {
                code: code.clone(),
                name: "Updated repository activity".to_string(),
                description: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.name, "Updated repository activity");
    assert!(updated.description.is_none());

    let inactive = repository.set_active(created.id, false).await.unwrap();
    assert!(!inactive.active);
    assert_eq!(
        repository.find_by_id(created.id).await.unwrap().unwrap(),
        inactive
    );

    let session_id = Uuid::new_v4();
    let now = Utc::now();
    sqlx::query(
        r#"
        INSERT INTO activity_sessions
            (id, teacher_id, teaching_context_id, state, started_at, ended_at,
             total_duration_seconds, version, created_at, updated_at)
        VALUES ($1, $2, '00000000-0000-0000-0000-000000000000',
                'Started', $3, NULL, NULL, 1, $3, $3)
        "#,
    )
    .bind(session_id)
    .bind(Uuid::new_v4())
    .bind(now)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        r#"
        INSERT INTO activity_segments
            (id, session_id, activity_definition_id, started_at, ended_at,
             notes, version, created_at, updated_at)
        VALUES ($1, $2, $3, $4, NULL, NULL, 1, $4, $4)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(session_id)
    .bind(created.id)
    .bind(now)
    .execute(&pool)
    .await
    .unwrap();

    assert_eq!(
        repository.delete(created.id).await,
        Err(RepositoryError::EntityInUse)
    );

    sqlx::query("DELETE FROM activity_sessions WHERE id = $1")
        .bind(session_id)
        .execute(&pool)
        .await
        .unwrap();
    repository.delete(created.id).await.unwrap();
    assert!(repository.find_by_id(created.id).await.unwrap().is_none());
}
