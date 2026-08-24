use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    application::academic::pedagogical_model_repository::{
        CreatePedagogicalModel, PedagogicalModelQuery, PedagogicalModelRepository,
        UpdatePedagogicalModel,
    },
    domain::activity::repository_error::RepositoryError,
    infrastructure::persistence::postgres::pedagogical_model_repository::SqlxPedagogicalModelRepository,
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
async fn pedagogical_model_repository_supports_crud_filters_and_case_insensitive_code() {
    let repository = SqlxPedagogicalModelRepository::new(test_pool().await);
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let code = format!("MODEL_{unique}");
    let created = repository
        .create(&CreatePedagogicalModel {
            code: code.clone(),
            name: format!("Model {unique}"),
        })
        .await
        .unwrap();
    assert!(created.active);

    assert_eq!(
        repository
            .create(&CreatePedagogicalModel {
                code: code.to_lowercase(),
                name: "Duplicate".to_string(),
            })
            .await,
        Err(RepositoryError::DuplicateKey)
    );

    let listed = repository
        .list(&PedagogicalModelQuery {
            active: Some(true),
            search: Some(unique.clone()),
            limit: 20,
            offset: 0,
        })
        .await
        .unwrap();
    assert_eq!(listed.len(), 1);

    let updated = repository
        .update(
            created.id,
            &UpdatePedagogicalModel {
                code,
                name: format!("Updated model {unique}"),
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.name, format!("Updated model {unique}"));
    assert!(
        !repository
            .set_active(created.id, false)
            .await
            .unwrap()
            .active
    );
    repository.delete(created.id).await.unwrap();
}
