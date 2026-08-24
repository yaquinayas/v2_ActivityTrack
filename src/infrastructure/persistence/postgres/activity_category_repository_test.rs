use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    application::academic::{
        activity_category_repository::{
            ActivityCategoryQuery, ActivityCategoryRepository, CreateActivityCategory,
            UpdateActivityCategory,
        },
        pedagogical_model_repository::{CreatePedagogicalModel, PedagogicalModelRepository},
    },
    domain::activity::repository_error::RepositoryError,
    infrastructure::persistence::postgres::{
        activity_category_repository::SqlxActivityCategoryRepository,
        pedagogical_model_repository::SqlxPedagogicalModelRepository,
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
async fn activity_category_repository_enforces_model_scope_order_and_active_model() {
    let pool = test_pool().await;
    let model_repository = SqlxPedagogicalModelRepository::new(pool.clone());
    let repository = SqlxActivityCategoryRepository::new(pool);
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let model = model_repository
        .create(&CreatePedagogicalModel {
            code: format!("CATEGORY_MODEL_{unique}"),
            name: format!("Category model {unique}"),
        })
        .await
        .unwrap();
    let first = repository
        .create(&CreateActivityCategory {
            model_id: model.id,
            code: "SECOND".to_string(),
            name: "Second".to_string(),
            sort_order: 2,
        })
        .await
        .unwrap();
    let second = repository
        .create(&CreateActivityCategory {
            model_id: model.id,
            code: "FIRST".to_string(),
            name: "First".to_string(),
            sort_order: 1,
        })
        .await
        .unwrap();

    assert_eq!(
        repository
            .create(&CreateActivityCategory {
                model_id: model.id,
                code: "first".to_string(),
                name: "Duplicate".to_string(),
                sort_order: 3,
            })
            .await,
        Err(RepositoryError::DuplicateKey)
    );
    let listed = repository
        .list(&ActivityCategoryQuery {
            model_id: model.id,
            active: Some(true),
            search: None,
            effective_only: true,
            limit: 20,
            offset: 0,
        })
        .await
        .unwrap();
    assert_eq!(
        listed
            .iter()
            .map(|item| item.sort_order)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );

    repository
        .update(
            first.id,
            &UpdateActivityCategory {
                code: "THIRD".to_string(),
                name: "Third".to_string(),
                sort_order: 3,
            },
        )
        .await
        .unwrap();
    repository.set_active(first.id, false).await.unwrap();
    model_repository.set_active(model.id, false).await.unwrap();
    assert!(
        repository
            .list(&ActivityCategoryQuery {
                model_id: model.id,
                active: Some(true),
                search: None,
                effective_only: true,
                limit: 20,
                offset: 0,
            })
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        repository.set_active(first.id, true).await,
        Err(RepositoryError::InactiveReference)
    );
    assert_eq!(
        model_repository.delete(model.id).await,
        Err(RepositoryError::EntityInUse)
    );

    repository.delete(first.id).await.unwrap();
    repository.delete(second.id).await.unwrap();
    model_repository.delete(model.id).await.unwrap();
}

#[tokio::test]
async fn addie_seed_contains_the_five_ordered_categories() {
    let pool = test_pool().await;
    let codes: Vec<String> = sqlx::query_scalar(
        r#"
        SELECT category.code
        FROM activity_categories AS category
        INNER JOIN pedagogical_models AS model ON model.id = category.model_id
        WHERE model.code = 'ADDIE'
        ORDER BY category.sort_order
        "#,
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        codes,
        vec![
            "ANALYSIS",
            "DESIGN",
            "DEVELOPMENT",
            "IMPLEMENTATION",
            "EVALUATION"
        ]
    );
}
