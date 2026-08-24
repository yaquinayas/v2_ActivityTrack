use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    application::academic::activity_availability_repository::{
        ActivityAvailabilityQuery, ActivityAvailabilityRepository, CreateActivityAvailability,
    },
    application::activity::activity_definition_repository::{
        ActivityDefinitionRepository, ContextualActivityDefinitionQuery,
    },
    domain::activity::repository_error::RepositoryError,
    infrastructure::persistence::postgres::{
        activity_availability_repository::SqlxActivityAvailabilityRepository,
        activity_definition_repository::SqlxActivityDefinitionRepository,
    },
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
async fn activity_availability_supports_filters_uniqueness_and_active_relations() {
    let pool = test_pool().await;
    let repository = SqlxActivityAvailabilityRepository::new(pool.clone());
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();

    let period_type_id: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_period_types (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("AV_TYPE_{unique}"))
    .bind(format!("Availability type {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let period_id: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_periods (code, label, academic_period_type_id, start_date, end_date) VALUES ($1, $2, $3, '2099-01-01', '2099-06-30') RETURNING id",
    )
    .bind(format!("AV_PERIOD_{unique}"))
    .bind(format!("Availability period {unique}"))
    .bind(period_type_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let course_id: Uuid =
        sqlx::query_scalar("INSERT INTO courses (code, name) VALUES ($1, $2) RETURNING id")
            .bind(format!("AV_COURSE_{unique}"))
            .bind(format!("Availability course {unique}"))
            .fetch_one(&pool)
            .await
            .unwrap();
    let group_id: Uuid = sqlx::query_scalar(
        "INSERT INTO groups (course_id, code, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(course_id)
    .bind(format!("AV_GROUP_{unique}"))
    .bind(format!("Availability group {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let model_id: Uuid = sqlx::query_scalar(
        "INSERT INTO pedagogical_models (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("AV_MODEL_{unique}"))
    .bind(format!("Availability model {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let category_id: Uuid = sqlx::query_scalar(
        "INSERT INTO activity_categories (model_id, code, name, sort_order) VALUES ($1, $2, $3, 1) RETURNING id",
    )
    .bind(model_id)
    .bind(format!("AV_CATEGORY_{unique}"))
    .bind(format!("Availability category {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let activity_id: Uuid = sqlx::query_scalar(
        "INSERT INTO activity_definitions (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("AV_ACTIVITY_{unique}"))
    .bind(format!("Availability activity {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO activity_catalog_entries (activity_id, model_id, category_id) VALUES ($1, $2, $3)",
    )
    .bind(activity_id)
    .bind(model_id)
    .bind(category_id)
    .execute(&pool)
    .await
    .unwrap();

    let command = CreateActivityAvailability {
        activity_id,
        academic_period_id: period_id,
        group_id,
    };
    let created = repository.create(&command).await.unwrap();
    assert!(created.active);
    assert_eq!(
        repository.create(&command).await,
        Err(RepositoryError::DuplicateKey)
    );

    let listed = repository
        .list(&ActivityAvailabilityQuery {
            activity_id: Some(activity_id),
            academic_period_id: Some(period_id),
            course_id: Some(course_id),
            group_id: Some(group_id),
            active: Some(true),
            limit: 20,
            offset: 0,
        })
        .await
        .unwrap();
    assert_eq!(listed.len(), 1);

    let context_id: Uuid = sqlx::query_scalar(
        "INSERT INTO teaching_contexts (teacher_id, academic_period_id, group_id) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(period_id)
    .bind(group_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let contextual = SqlxActivityDefinitionRepository::new(pool.clone())
        .list_contextual(&ContextualActivityDefinitionQuery {
            teaching_context_id: context_id,
            category_id: Some(category_id),
            search: Some(unique.clone()),
            limit: 20,
            offset: 0,
        })
        .await
        .unwrap();
    assert_eq!(contextual.len(), 1);
    assert_eq!(contextual[0].definition.id, activity_id);
    assert_eq!(contextual[0].model.id, model_id);
    assert_eq!(contextual[0].category.id, category_id);

    repository.set_active(created.id, false).await.unwrap();
    sqlx::query("UPDATE courses SET active = false WHERE id = $1")
        .bind(course_id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        repository.set_active(created.id, true).await,
        Err(RepositoryError::InactiveReference)
    );

    repository.delete(created.id).await.unwrap();
    sqlx::query("DELETE FROM teaching_contexts WHERE id = $1")
        .bind(context_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM activity_catalog_entries WHERE activity_id = $1")
        .bind(activity_id)
        .execute(&pool)
        .await
        .unwrap();
    for (sql, id) in [
        (
            "DELETE FROM activity_definitions WHERE id = $1",
            activity_id,
        ),
        ("DELETE FROM activity_categories WHERE id = $1", category_id),
        ("DELETE FROM pedagogical_models WHERE id = $1", model_id),
        ("DELETE FROM groups WHERE id = $1", group_id),
        ("DELETE FROM courses WHERE id = $1", course_id),
        ("DELETE FROM academic_periods WHERE id = $1", period_id),
        (
            "DELETE FROM academic_period_types WHERE id = $1",
            period_type_id,
        ),
    ] {
        sqlx::query(sql).bind(id).execute(&pool).await.unwrap();
    }
}
