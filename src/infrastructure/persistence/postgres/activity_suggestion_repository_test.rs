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
    pool: &PgPool,
    repository: &SqlxActivitySuggestionRepository,
    teacher_id: Uuid,
) -> crate::domain::activity_suggestion::ActivitySuggestion {
    let teaching_context_id = create_current_context(pool, teacher_id).await;
    let category_id: Uuid = sqlx::query_scalar(
        r#"
        SELECT category.id FROM activity_categories AS category
        INNER JOIN pedagogical_models AS model ON model.id = category.model_id
        WHERE model.code = 'ADDIE' AND category.code = 'ANALYSIS'
        "#,
    )
    .fetch_one(pool)
    .await
    .unwrap();
    repository
        .create(&CreateActivitySuggestion {
            teacher_id,
            category_id,
            teaching_context_id,
            proposed_name: "Suggested activity".to_string(),
            proposed_description: Some("Description".to_string()),
        })
        .await
        .unwrap()
}

async fn create_current_context(pool: &PgPool, teacher_id: Uuid) -> Uuid {
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let period_type_id: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_period_types (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("SUG_TYPE_{unique}"))
    .bind(format!("Suggestion type {unique}"))
    .fetch_one(pool)
    .await
    .unwrap();
    let period_id: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_periods (code, label, academic_period_type_id, start_date, end_date) VALUES ($1, $2, $3, CURRENT_DATE - 1, CURRENT_DATE + 1) RETURNING id",
    )
    .bind(format!("SUG_PERIOD_{unique}"))
    .bind(format!("Suggestion period {unique}"))
    .bind(period_type_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let course_id: Uuid =
        sqlx::query_scalar("INSERT INTO courses (code, name) VALUES ($1, $2) RETURNING id")
            .bind(format!("SUG_COURSE_{unique}"))
            .bind(format!("Suggestion course {unique}"))
            .fetch_one(pool)
            .await
            .unwrap();
    let group_id: Uuid = sqlx::query_scalar(
        "INSERT INTO groups (course_id, code, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(course_id)
    .bind(format!("SUG_GROUP_{unique}"))
    .bind(format!("Suggestion group {unique}"))
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query_scalar(
        "INSERT INTO teaching_contexts (teacher_id, academic_period_id, group_id) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(teacher_id)
    .bind(period_id)
    .bind(group_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn delete_context_fixture(pool: &PgPool, context_id: Uuid) {
    let relation: (Uuid, Uuid, Uuid, Uuid) = sqlx::query_as(
        r#"
        SELECT context.academic_period_id, context.group_id, group_record.course_id,
               period.academic_period_type_id
        FROM teaching_contexts AS context
        INNER JOIN groups AS group_record ON group_record.id = context.group_id
        INNER JOIN academic_periods AS period ON period.id = context.academic_period_id
        WHERE context.id = $1
        "#,
    )
    .bind(context_id)
    .fetch_one(pool)
    .await
    .unwrap();
    for (sql, id) in [
        ("DELETE FROM teaching_contexts WHERE id = $1", context_id),
        ("DELETE FROM groups WHERE id = $1", relation.1),
        ("DELETE FROM courses WHERE id = $1", relation.2),
        ("DELETE FROM academic_periods WHERE id = $1", relation.0),
        (
            "DELETE FROM academic_period_types WHERE id = $1",
            relation.3,
        ),
    ] {
        sqlx::query(sql).bind(id).execute(pool).await.unwrap();
    }
}

#[tokio::test]
async fn suggestion_repository_updates_and_physically_deletes_pending() {
    let pool = test_pool().await;
    let repository = SqlxActivitySuggestionRepository::new(pool.clone());
    let teacher_id = Uuid::new_v4();
    let suggestion = create_pending(&pool, &repository, teacher_id).await;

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
    delete_context_fixture(&pool, suggestion.teaching_context_id).await;
}

#[tokio::test]
async fn suggestion_approval_rolls_back_when_category_becomes_inactive() {
    let pool = test_pool().await;
    let repository = SqlxActivitySuggestionRepository::new(pool.clone());
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let model_id: Uuid = sqlx::query_scalar(
        "INSERT INTO pedagogical_models (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("SUGGESTION_MODEL_{unique}"))
    .bind(format!("Suggestion model {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let category_id: Uuid = sqlx::query_scalar(
        "INSERT INTO activity_categories (model_id, code, name, sort_order) VALUES ($1, 'TEST', 'Test', 1) RETURNING id",
    )
    .bind(model_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let teacher_id = Uuid::new_v4();
    let teaching_context_id = create_current_context(&pool, teacher_id).await;
    let suggestion = repository
        .create(&CreateActivitySuggestion {
            teacher_id,
            category_id,
            teaching_context_id,
            proposed_name: "Inactive category".to_string(),
            proposed_description: None,
        })
        .await
        .unwrap();
    sqlx::query("UPDATE activity_categories SET active = false WHERE id = $1")
        .bind(category_id)
        .execute(&pool)
        .await
        .unwrap();
    let code = format!("INACTIVE_{unique}");
    assert_eq!(
        repository
            .review_pending(
                suggestion.id,
                Uuid::new_v4(),
                &ReviewActivitySuggestion::Approve {
                    review_comment: "Approve".to_string(),
                    code: code.clone(),
                    name: "Should rollback".to_string(),
                    description: None,
                },
            )
            .await,
        Err(RepositoryError::InactiveReference)
    );
    let definition_exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM activity_definitions WHERE code = $1)")
            .bind(code)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!definition_exists);

    sqlx::query("DELETE FROM activity_suggestions WHERE id = $1")
        .bind(suggestion.id)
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
    delete_context_fixture(&pool, teaching_context_id).await;
}

#[tokio::test]
async fn suggestion_approval_rolls_back_when_teaching_context_becomes_inactive() {
    let pool = test_pool().await;
    let repository = SqlxActivitySuggestionRepository::new(pool.clone());
    let suggestion = create_pending(&pool, &repository, Uuid::new_v4()).await;
    sqlx::query("UPDATE teaching_contexts SET active = false WHERE id = $1")
        .bind(suggestion.teaching_context_id)
        .execute(&pool)
        .await
        .unwrap();
    let code = format!("INACTIVE_CONTEXT_{}", Uuid::new_v4().simple()).to_uppercase();

    assert_eq!(
        repository
            .review_pending(
                suggestion.id,
                Uuid::new_v4(),
                &ReviewActivitySuggestion::Approve {
                    review_comment: "Approve".to_string(),
                    code: code.clone(),
                    name: "Should rollback".to_string(),
                    description: None,
                },
            )
            .await,
        Err(RepositoryError::InactiveReference)
    );
    let definition_exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM activity_definitions WHERE code = $1)")
            .bind(code)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!definition_exists);

    sqlx::query("DELETE FROM activity_suggestions WHERE id = $1")
        .bind(suggestion.id)
        .execute(&pool)
        .await
        .unwrap();
    delete_context_fixture(&pool, suggestion.teaching_context_id).await;
}

#[tokio::test]
async fn suggestion_approval_and_cancellation_delete_unused_definition_atomically() {
    let pool = test_pool().await;
    let repository = SqlxActivitySuggestionRepository::new(pool.clone());
    let teacher_id = Uuid::new_v4();
    let reviewer_id = Uuid::new_v4();
    let suggestion = create_pending(&pool, &repository, teacher_id).await;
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
    let catalog_entry_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM activity_catalog_entries WHERE activity_id = $1 AND category_id = $2)",
    )
    .bind(definition_id)
    .bind(suggestion.category_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(catalog_entry_exists);
    let availability_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM activity_availabilities WHERE activity_id = $1)",
    )
    .bind(definition_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(availability_exists);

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
    let catalog_entry_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM activity_catalog_entries WHERE activity_id = $1)",
    )
    .bind(definition_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!catalog_entry_exists);
    let availability_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM activity_availabilities WHERE activity_id = $1)",
    )
    .bind(definition_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!availability_exists);

    sqlx::query("DELETE FROM activity_suggestions WHERE id = $1")
        .bind(suggestion.id)
        .execute(&pool)
        .await
        .unwrap();
    delete_context_fixture(&pool, suggestion.teaching_context_id).await;
}

#[tokio::test]
async fn suggestion_cancellation_rolls_back_when_definition_has_segments() {
    let pool = test_pool().await;
    let repository = SqlxActivitySuggestionRepository::new(pool.clone());
    let teacher_id = Uuid::new_v4();
    let suggestion = create_pending(&pool, &repository, teacher_id).await;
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
            (id, teacher_id, teaching_context_id, state, started_at, version,
             created_at, updated_at)
        VALUES ($1, $2, '00000000-0000-0000-0000-000000000000',
                'Started', $3, 1, $3, $3)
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
    delete_context_fixture(&pool, suggestion.teaching_context_id).await;
}

#[tokio::test]
async fn duplicate_definition_code_rolls_back_suggestion_approval() {
    let pool = test_pool().await;
    let repository = SqlxActivitySuggestionRepository::new(pool.clone());
    let suggestion = create_pending(&pool, &repository, Uuid::new_v4()).await;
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
    delete_context_fixture(&pool, suggestion.teaching_context_id).await;
}
