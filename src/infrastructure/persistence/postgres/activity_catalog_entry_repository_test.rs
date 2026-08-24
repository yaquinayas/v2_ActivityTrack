use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    application::academic::activity_catalog_entry_repository::{
        ActivityCatalogEntryQuery, ActivityCatalogEntryRepository, CreateActivityCatalogEntry,
    },
    domain::activity::repository_error::RepositoryError,
    infrastructure::persistence::postgres::activity_catalog_entry_repository::SqlxActivityCatalogEntryRepository,
};

async fn test_pool() -> PgPool {
    dotenvy::dotenv().ok();
    let url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await
        .unwrap()
}

#[tokio::test]
async fn activity_catalog_entry_enforces_single_matching_effective_classification() {
    let pool = test_pool().await;
    let repository = SqlxActivityCatalogEntryRepository::new(pool.clone());
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let activity_id: Uuid = sqlx::query_scalar(
        "INSERT INTO activity_definitions (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("CATALOG_{unique}"))
    .bind(format!("Catalog {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let model_id: Uuid = sqlx::query_scalar(
        "INSERT INTO pedagogical_models (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("CATALOG_MODEL_{unique}"))
    .bind(format!("Catalog model {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let category_id: Uuid = sqlx::query_scalar("INSERT INTO activity_categories (model_id, code, name, sort_order) VALUES ($1, 'TEST', 'Test', 1) RETURNING id").bind(model_id).fetch_one(&pool).await.unwrap();
    let other_model_id: Uuid = sqlx::query_scalar(
        "INSERT INTO pedagogical_models (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("OTHER_MODEL_{unique}"))
    .bind(format!("Other model {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let other_category_id: Uuid = sqlx::query_scalar("INSERT INTO activity_categories (model_id, code, name, sort_order) VALUES ($1, 'OTHER', 'Other', 1) RETURNING id").bind(other_model_id).fetch_one(&pool).await.unwrap();
    assert_eq!(
        repository
            .create(&CreateActivityCatalogEntry {
                activity_id,
                model_id,
                category_id: other_category_id,
            })
            .await,
        Err(RepositoryError::NotFound)
    );
    let command = CreateActivityCatalogEntry {
        activity_id,
        model_id,
        category_id,
    };
    let created = repository.create(&command).await.unwrap();
    assert_eq!(created.activity.id, activity_id);
    assert_eq!(created.model.id, model_id);
    assert_eq!(created.category.id, category_id);
    assert_eq!(
        repository.create(&command).await,
        Err(RepositoryError::DuplicateKey)
    );

    let listed = repository
        .list(&ActivityCatalogEntryQuery {
            activity_id: Some(activity_id),
            model_id: Some(model_id),
            category_id: Some(category_id),
            active: Some(true),
            search: Some(unique),
            effective_only: true,
            limit: 20,
            offset: 0,
        })
        .await
        .unwrap();
    assert_eq!(listed.len(), 1);
    repository
        .set_active(created.entry.id, false)
        .await
        .unwrap();
    sqlx::query("UPDATE activity_definitions SET active = false WHERE id = $1")
        .bind(activity_id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        repository.set_active(created.entry.id, true).await,
        Err(RepositoryError::InactiveReference)
    );
    assert!(
        repository
            .list(&ActivityCatalogEntryQuery {
                activity_id: Some(activity_id),
                model_id: None,
                category_id: None,
                active: Some(true),
                search: None,
                effective_only: true,
                limit: 20,
                offset: 0
            })
            .await
            .unwrap()
            .is_empty()
    );

    repository.delete(created.entry.id).await.unwrap();
    sqlx::query("DELETE FROM activity_categories WHERE id = $1")
        .bind(other_category_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM pedagogical_models WHERE id = $1")
        .bind(other_model_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM activity_categories WHERE id = $1")
        .bind(category_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM pedagogical_models WHERE id = $1")
        .bind(model_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM activity_definitions WHERE id = $1")
        .bind(activity_id)
        .execute(&pool)
        .await
        .unwrap();
}
