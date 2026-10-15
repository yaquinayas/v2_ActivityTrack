use std::sync::Arc;

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use chrono::{Duration, Utc};
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tower::ServiceExt;
use uuid::Uuid;

use crate::{
    application::auth::{AuthError, TokenValidator},
    domain::auth::AuthUser,
    infrastructure::persistence::postgres::persistence_service::PersistenceService,
    interfaces::http::router::{AppState, create_router, create_router_with_allowed_origin},
};

const VALID_TOKEN: &str = "valid-token";
const TEACHER_PERMISSION_ID: &str = "61817bfd-4f48-4084-ba52-c6edb040d9f7";
const ADMIN_PERMISSION_ID: &str = "3306fb9e-0ec3-4acd-9ca1-b21a8ed388ff";

struct TestTokenValidator {
    user: AuthUser,
}

#[tokio::test]
async fn academic_period_type_routes_apply_permissions_crud_and_active_filtering() {
    dotenvy::dotenv().ok();
    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to the PostgreSQL test database");
    let teacher_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));
    let admin_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![ADMIN_PERMISSION_ID.to_string()],
    ));
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let code = format!("HTTP_{unique}");

    let forbidden = teacher_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/academic-period-types",
            json!({ "code": code, "name": format!("Teacher {unique}") }),
        ))
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);

    let created_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/academic-period-types",
            json!({
                "code": code.to_lowercase(),
                "name": format!("HTTP period type {unique}")
            }),
        ))
        .await
        .unwrap();
    assert_eq!(created_response.status(), StatusCode::CREATED);
    let created = response_json(created_response).await;
    let period_type_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    assert_eq!(created["code"], code);
    assert_eq!(created["active"], true);

    let teacher_list = teacher_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/academic-period-types?active=false&search={unique}"
        )))
        .await
        .unwrap();
    assert_eq!(teacher_list.status(), StatusCode::OK);
    assert_eq!(
        response_json(teacher_list).await.as_array().unwrap().len(),
        1
    );

    let updated_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PUT",
            &format!("/academic-period-types/{period_type_id}"),
            json!({ "code": code, "name": format!("Updated {unique}") }),
        ))
        .await
        .unwrap();
    assert_eq!(updated_response.status(), StatusCode::OK);
    assert_eq!(
        response_json(updated_response).await["name"],
        format!("Updated {unique}")
    );

    let status_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            &format!("/academic-period-types/{period_type_id}/status"),
            json!({ "active": false }),
        ))
        .await
        .unwrap();
    assert_eq!(status_response.status(), StatusCode::OK);
    assert_eq!(response_json(status_response).await["active"], false);

    let teacher_detail = teacher_router
        .oneshot(authenticated_get(&format!(
            "/academic-period-types/{period_type_id}"
        )))
        .await
        .unwrap();
    assert_eq!(teacher_detail.status(), StatusCode::NOT_FOUND);

    let admin_list = admin_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/academic-period-types?active=false&search={unique}"
        )))
        .await
        .unwrap();
    assert_eq!(admin_list.status(), StatusCode::OK);
    assert_eq!(response_json(admin_list).await.as_array().unwrap().len(), 1);

    let deleted = admin_router
        .oneshot(
            Request::delete(format!("/academic-period-types/{period_type_id}"))
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn academic_period_routes_apply_permissions_validation_and_active_filtering() {
    dotenvy::dotenv().ok();
    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to the PostgreSQL test database");
    let teacher_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));
    let admin_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![ADMIN_PERMISSION_ID.to_string()],
    ));
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let period_type_id: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO academic_period_types (code, name)
        VALUES ($1, $2)
        RETURNING id
        "#,
    )
    .bind(format!("HTTP_PERIOD_TYPE_{unique}"))
    .bind(format!("HTTP period type {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let code = format!("HTTP_PERIOD_{unique}");
    let payload = json!({
        "code": code.to_lowercase(),
        "label": format!("Academic period {unique}"),
        "academic_period_type_id": period_type_id,
        "start_date": "2026-01-01",
        "end_date": "2026-06-30"
    });

    let forbidden = teacher_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/academic-periods",
            payload.clone(),
        ))
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);

    let created_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/academic-periods",
            payload,
        ))
        .await
        .unwrap();
    assert_eq!(created_response.status(), StatusCode::CREATED);
    let created = response_json(created_response).await;
    let period_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    assert_eq!(created["code"], code);
    assert_eq!(
        created["academic_period_type_id"],
        period_type_id.to_string()
    );

    let invalid_range = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/academic-periods",
            json!({
                "code": format!("INVALID_{unique}"),
                "label": "Invalid range",
                "academic_period_type_id": period_type_id,
                "start_date": "2026-07-01",
                "end_date": "2026-01-01"
            }),
        ))
        .await
        .unwrap();
    assert_eq!(invalid_range.status(), StatusCode::BAD_REQUEST);

    let status_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            &format!("/academic-periods/{period_id}/status"),
            json!({ "active": false }),
        ))
        .await
        .unwrap();
    assert_eq!(status_response.status(), StatusCode::OK);

    let teacher_detail = teacher_router
        .oneshot(authenticated_get(&format!("/academic-periods/{period_id}")))
        .await
        .unwrap();
    assert_eq!(teacher_detail.status(), StatusCode::NOT_FOUND);

    let admin_list = admin_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/academic-periods?active=false&search={unique}"
        )))
        .await
        .unwrap();
    assert_eq!(admin_list.status(), StatusCode::OK);
    assert_eq!(response_json(admin_list).await.as_array().unwrap().len(), 1);

    let deleted = admin_router
        .oneshot(
            Request::delete(format!("/academic-periods/{period_id}"))
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);

    sqlx::query("DELETE FROM academic_period_types WHERE id = $1")
        .bind(period_type_id)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn course_routes_apply_permissions_crud_and_active_filtering() {
    dotenvy::dotenv().ok();
    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to the PostgreSQL test database");
    let teacher_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));
    let admin_router = create_router(app_state(
        pool,
        Uuid::new_v4(),
        vec![ADMIN_PERMISSION_ID.to_string()],
    ));
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let code = format!("HTTP_COURSE_{unique}");

    let forbidden = teacher_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/courses",
            json!({ "code": code, "name": "Forbidden" }),
        ))
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);

    let created_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/courses",
            json!({ "code": code.to_lowercase(), "name": format!("Course {unique}") }),
        ))
        .await
        .unwrap();
    assert_eq!(created_response.status(), StatusCode::CREATED);
    let created = response_json(created_response).await;
    let course_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    assert_eq!(created["code"], code);

    let updated = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PUT",
            &format!("/courses/{course_id}"),
            json!({ "code": code, "name": format!("Updated {unique}") }),
        ))
        .await
        .unwrap();
    assert_eq!(updated.status(), StatusCode::OK);

    let inactive = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            &format!("/courses/{course_id}/status"),
            json!({ "active": false }),
        ))
        .await
        .unwrap();
    assert_eq!(inactive.status(), StatusCode::OK);

    let hidden = teacher_router
        .oneshot(authenticated_get(&format!("/courses/{course_id}")))
        .await
        .unwrap();
    assert_eq!(hidden.status(), StatusCode::NOT_FOUND);

    let listed = admin_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/courses?active=false&search={unique}"
        )))
        .await
        .unwrap();
    assert_eq!(listed.status(), StatusCode::OK);
    assert_eq!(response_json(listed).await.as_array().unwrap().len(), 1);

    let deleted = admin_router
        .oneshot(
            Request::delete(format!("/courses/{course_id}"))
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn group_routes_require_course_and_apply_permissions_and_active_filtering() {
    dotenvy::dotenv().ok();
    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to the PostgreSQL test database");
    let teacher_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));
    let admin_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![ADMIN_PERMISSION_ID.to_string()],
    ));
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let course_id: Uuid =
        sqlx::query_scalar("INSERT INTO courses (code, name) VALUES ($1, $2) RETURNING id")
            .bind(format!("GROUP_HTTP_COURSE_{unique}"))
            .bind(format!("Group HTTP course {unique}"))
            .fetch_one(&pool)
            .await
            .unwrap();

    let missing_course_filter = teacher_router
        .clone()
        .oneshot(authenticated_get("/groups"))
        .await
        .unwrap();
    assert_eq!(missing_course_filter.status(), StatusCode::BAD_REQUEST);

    let forbidden = teacher_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/groups",
            json!({ "course_id": course_id, "code": "A", "name": "Group A" }),
        ))
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);

    let created_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/groups",
            json!({ "course_id": course_id, "code": "a", "name": "Group A" }),
        ))
        .await
        .unwrap();
    assert_eq!(created_response.status(), StatusCode::CREATED);
    let created = response_json(created_response).await;
    let group_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    assert_eq!(created["code"], "A");
    assert_eq!(created["course_id"], course_id.to_string());

    let updated = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PUT",
            &format!("/groups/{group_id}"),
            json!({ "code": "B", "name": "Group B" }),
        ))
        .await
        .unwrap();
    assert_eq!(updated.status(), StatusCode::OK);

    let inactive = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            &format!("/groups/{group_id}/status"),
            json!({ "active": false }),
        ))
        .await
        .unwrap();
    assert_eq!(inactive.status(), StatusCode::OK);

    let teacher_list = teacher_router
        .oneshot(authenticated_get(&format!(
            "/groups?course_id={course_id}&active=false"
        )))
        .await
        .unwrap();
    assert_eq!(teacher_list.status(), StatusCode::OK);
    assert!(
        response_json(teacher_list)
            .await
            .as_array()
            .unwrap()
            .is_empty()
    );

    let deleted = admin_router
        .oneshot(
            Request::delete(format!("/groups/{group_id}"))
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);

    sqlx::query("DELETE FROM courses WHERE id = $1")
        .bind(course_id)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn teaching_context_routes_are_admin_only_and_support_assignment_lifecycle() {
    dotenvy::dotenv().ok();
    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to the PostgreSQL test database");
    let teacher_id = Uuid::new_v4();
    let teacher_router = create_router(app_state(
        pool.clone(),
        teacher_id,
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));
    let admin_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![ADMIN_PERMISSION_ID.to_string()],
    ));
    let unauthorized_router = create_router(app_state(pool.clone(), teacher_id, Vec::new()));
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    sqlx::query("INSERT INTO teachers (id, email) VALUES ($1, $2)")
        .bind(teacher_id)
        .bind("context.teacher@example.com")
        .execute(&pool)
        .await
        .unwrap();
    let period_type_id: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_period_types (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("CONTEXT_HTTP_TYPE_{unique}"))
    .bind(format!("Context HTTP type {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let today = Utc::now().date_naive();
    let period_id: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_periods (code, label, academic_period_type_id, start_date, end_date) VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(format!("CONTEXT_HTTP_PERIOD_{unique}"))
    .bind(format!("Context HTTP period {unique}"))
    .bind(period_type_id)
    .bind(today - Duration::days(1))
    .bind(today + Duration::days(1))
    .fetch_one(&pool)
    .await
    .unwrap();
    let course_id: Uuid =
        sqlx::query_scalar("INSERT INTO courses (code, name) VALUES ($1, $2) RETURNING id")
            .bind(format!("CONTEXT_HTTP_COURSE_{unique}"))
            .bind(format!("Context HTTP course {unique}"))
            .fetch_one(&pool)
            .await
            .unwrap();
    let group_id: Uuid = sqlx::query_scalar(
        "INSERT INTO groups (course_id, code, name) VALUES ($1, 'A', 'Group A') RETURNING id",
    )
    .bind(course_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let payload = json!({
        "teacher_id": teacher_id,
        "academic_period_id": period_id,
        "group_id": group_id
    });

    let unauthorized = unauthorized_router
        .oneshot(authenticated_get("/users/me/teaching-contexts"))
        .await
        .unwrap();
    assert_eq!(unauthorized.status(), StatusCode::FORBIDDEN);

    let admin_access = admin_router
        .clone()
        .oneshot(authenticated_get("/users/me/teaching-contexts"))
        .await
        .unwrap();
    assert_eq!(admin_access.status(), StatusCode::OK);

    let forbidden = teacher_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/teaching-contexts",
            payload.clone(),
        ))
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);

    let created_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/teaching-contexts",
            payload,
        ))
        .await
        .unwrap();
    assert_eq!(created_response.status(), StatusCode::CREATED);
    let created = response_json(created_response).await;
    let context_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    assert_eq!(created["teacher_id"], teacher_id.to_string());
    assert_eq!(created["teacher_email"], "context.teacher@example.com");
    assert_eq!(created["academic_period_id"], period_id.to_string());
    assert_eq!(created["group_id"], group_id.to_string());

    let mine = teacher_router
        .clone()
        .oneshot(authenticated_get("/users/me/teaching-contexts"))
        .await
        .unwrap();
    assert_eq!(mine.status(), StatusCode::OK);
    let mine = response_json(mine).await;
    assert_eq!(mine["contexts"].as_array().unwrap().len(), 1);
    assert_eq!(mine["contexts"][0]["id"], context_id.to_string());
    assert_eq!(mine["contexts"][0]["period"]["id"], period_id.to_string());
    assert_eq!(mine["contexts"][0]["course"]["id"], course_id.to_string());
    assert_eq!(mine["contexts"][0]["group"]["id"], group_id.to_string());

    let listed = admin_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/teaching-contexts?teacher_id={teacher_id}&course_id={course_id}&active=true"
        )))
        .await
        .unwrap();
    assert_eq!(listed.status(), StatusCode::OK);
    let listed = response_json(listed).await;
    assert_eq!(listed.as_array().unwrap().len(), 1);
    assert_eq!(listed[0]["teacher_email"], "context.teacher@example.com");

    let inactive = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            &format!("/teaching-contexts/{context_id}/status"),
            json!({ "active": false }),
        ))
        .await
        .unwrap();
    assert_eq!(inactive.status(), StatusCode::OK);

    let hidden = teacher_router
        .oneshot(authenticated_get("/users/me/teaching-contexts"))
        .await
        .unwrap();
    assert_eq!(hidden.status(), StatusCode::OK);
    assert!(
        response_json(hidden).await["contexts"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let deleted = admin_router
        .oneshot(
            Request::delete(format!("/teaching-contexts/{context_id}"))
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);

    sqlx::query("DELETE FROM groups WHERE id = $1")
        .bind(group_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM courses WHERE id = $1")
        .bind(course_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM academic_periods WHERE id = $1")
        .bind(period_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM academic_period_types WHERE id = $1")
        .bind(period_type_id)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM teachers WHERE id = $1")
        .bind(teacher_id)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn pedagogical_model_routes_apply_permissions_crud_and_active_filtering() {
    dotenvy::dotenv().ok();
    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to the PostgreSQL test database");
    let teacher_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));
    let admin_router = create_router(app_state(
        pool,
        Uuid::new_v4(),
        vec![ADMIN_PERMISSION_ID.to_string()],
    ));
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let payload = json!({
        "code": format!("MODEL_HTTP_{unique}"),
        "name": format!("Model HTTP {unique}")
    });

    let forbidden = teacher_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/pedagogical-models",
            payload.clone(),
        ))
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);

    let created_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/pedagogical-models",
            payload,
        ))
        .await
        .unwrap();
    assert_eq!(created_response.status(), StatusCode::CREATED);
    let created = response_json(created_response).await;
    let model_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();

    let teacher_list = teacher_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/pedagogical-models?active=false&search={unique}"
        )))
        .await
        .unwrap();
    assert_eq!(teacher_list.status(), StatusCode::OK);
    assert_eq!(
        response_json(teacher_list).await.as_array().unwrap().len(),
        1
    );

    let updated = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PUT",
            &format!("/pedagogical-models/{model_id}"),
            json!({
                "code": format!("MODEL_HTTP_{unique}"),
                "name": format!("Updated model {unique}")
            }),
        ))
        .await
        .unwrap();
    assert_eq!(updated.status(), StatusCode::OK);

    let inactive = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            &format!("/pedagogical-models/{model_id}/status"),
            json!({ "active": false }),
        ))
        .await
        .unwrap();
    assert_eq!(inactive.status(), StatusCode::OK);

    let hidden = teacher_router
        .oneshot(authenticated_get(&format!(
            "/pedagogical-models?search={unique}"
        )))
        .await
        .unwrap();
    assert!(response_json(hidden).await.as_array().unwrap().is_empty());

    let deleted = admin_router
        .oneshot(
            Request::delete(format!("/pedagogical-models/{model_id}"))
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn activity_category_routes_require_model_and_apply_effective_active_filtering() {
    dotenvy::dotenv().ok();
    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to the PostgreSQL test database");
    let teacher_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));
    let admin_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![ADMIN_PERMISSION_ID.to_string()],
    ));
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let model_id: Uuid = sqlx::query_scalar(
        "INSERT INTO pedagogical_models (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("CATEGORY_HTTP_MODEL_{unique}"))
    .bind(format!("Category HTTP model {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();

    let missing_model = teacher_router
        .clone()
        .oneshot(authenticated_get("/activity-categories"))
        .await
        .unwrap();
    assert_eq!(missing_model.status(), StatusCode::BAD_REQUEST);

    let payload = json!({
        "model_id": model_id,
        "code": "analysis_http",
        "name": "Analysis HTTP",
        "sort_order": 1
    });
    let forbidden = teacher_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/activity-categories",
            payload.clone(),
        ))
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);

    let created_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/activity-categories",
            payload,
        ))
        .await
        .unwrap();
    assert_eq!(created_response.status(), StatusCode::CREATED);
    let created = response_json(created_response).await;
    let category_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    assert_eq!(created["model_id"], model_id.to_string());
    assert_eq!(created["code"], "ANALYSIS_HTTP");

    let listed = teacher_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/activity-categories?model_id={model_id}&active=false"
        )))
        .await
        .unwrap();
    assert_eq!(listed.status(), StatusCode::OK);
    assert_eq!(response_json(listed).await.as_array().unwrap().len(), 1);

    let updated = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PUT",
            &format!("/activity-categories/{category_id}"),
            json!({ "code": "DESIGN_HTTP", "name": "Design HTTP", "sort_order": 2 }),
        ))
        .await
        .unwrap();
    assert_eq!(updated.status(), StatusCode::OK);

    let model_inactive = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            &format!("/pedagogical-models/{model_id}/status"),
            json!({ "active": false }),
        ))
        .await
        .unwrap();
    assert_eq!(model_inactive.status(), StatusCode::OK);

    let hidden = teacher_router
        .oneshot(authenticated_get(&format!(
            "/activity-categories?model_id={model_id}"
        )))
        .await
        .unwrap();
    assert!(response_json(hidden).await.as_array().unwrap().is_empty());

    let deleted = admin_router
        .clone()
        .oneshot(
            Request::delete(format!("/activity-categories/{category_id}"))
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);
    let model_deleted = admin_router
        .oneshot(
            Request::delete(format!("/pedagogical-models/{model_id}"))
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(model_deleted.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn activity_catalog_entry_routes_enforce_permissions_identity_and_effective_state() {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("TEST_DATABASE_URL").unwrap();
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .unwrap();
    let teacher_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));
    let admin_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![ADMIN_PERMISSION_ID.to_string()],
    ));
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let activity_id: Uuid = sqlx::query_scalar(
        "INSERT INTO activity_definitions (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("CATALOG_HTTP_{unique}"))
    .bind(format!("Catalog HTTP {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let model_id: Uuid = sqlx::query_scalar(
        "INSERT INTO pedagogical_models (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("CATALOG_HTTP_MODEL_{unique}"))
    .bind(format!("Catalog HTTP model {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let category_id: Uuid = sqlx::query_scalar("INSERT INTO activity_categories (model_id, code, name, sort_order) VALUES ($1, 'TEST', 'Test', 1) RETURNING id").bind(model_id).fetch_one(&pool).await.unwrap();
    let payload =
        json!({ "activity_id": activity_id, "model_id": model_id, "category_id": category_id });

    let forbidden = teacher_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/activity-catalog-entries",
            payload.clone(),
        ))
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);
    let created_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/activity-catalog-entries",
            payload,
        ))
        .await
        .unwrap();
    assert_eq!(created_response.status(), StatusCode::CREATED);
    let created = response_json(created_response).await;
    let entry_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    assert_eq!(created["activity"]["id"], activity_id.to_string());
    assert_eq!(created["category"]["id"], category_id.to_string());

    let listed = teacher_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/activity-catalog-entries?activity_id={activity_id}&active=false"
        )))
        .await
        .unwrap();
    assert_eq!(response_json(listed).await.as_array().unwrap().len(), 1);
    let inactive = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            &format!("/activity-catalog-entries/{entry_id}/status"),
            json!({ "active": false }),
        ))
        .await
        .unwrap();
    assert_eq!(inactive.status(), StatusCode::OK);
    let hidden = teacher_router
        .oneshot(authenticated_get(&format!(
            "/activity-catalog-entries?activity_id={activity_id}"
        )))
        .await
        .unwrap();
    assert!(response_json(hidden).await.as_array().unwrap().is_empty());
    let deleted = admin_router
        .oneshot(
            Request::delete(format!("/activity-catalog-entries/{entry_id}"))
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);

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

impl TokenValidator for TestTokenValidator {
    fn validate(&self, token: &str) -> Result<AuthUser, AuthError> {
        if token == VALID_TOKEN {
            Ok(self.user.clone())
        } else {
            Err(AuthError::InvalidToken)
        }
    }
}

fn app_state(pool: PgPool, teacher_id: Uuid, permissions: Vec<String>) -> AppState {
    AppState::new(
        Arc::new(PersistenceService::new(pool)),
        Arc::new(TestTokenValidator {
            user: AuthUser {
                user_id: teacher_id,
                email: "teacher@example.com".to_string(),
                perms: permissions,
            },
        }),
        TEACHER_PERMISSION_ID.to_string(),
        ADMIN_PERMISSION_ID.to_string(),
    )
}

fn test_router() -> axum::Router {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://localhost/activity_tracking_router_test")
        .unwrap();

    create_router(app_state(
        pool,
        Uuid::new_v4(),
        vec![TEACHER_PERMISSION_ID.to_string()],
    ))
}

async fn postgres_test_context(teacher_id: Uuid) -> (PgPool, axum::Router) {
    dotenvy::dotenv().ok();

    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to the PostgreSQL test database");
    let router = create_router(app_state(
        pool.clone(),
        teacher_id,
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));

    (pool, router)
}

async fn create_batch_test_context(pool: &PgPool, teacher_id: Uuid) -> Uuid {
    sqlx::query_scalar(
        r#"
        INSERT INTO teaching_contexts (teacher_id, academic_period_id, group_id)
        VALUES ($1, '00000000-0000-0000-0000-000000000102',
                    '00000000-0000-0000-0000-000000000104')
        RETURNING id
        "#,
    )
    .bind(teacher_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn delete_batch_test_context(pool: &PgPool, context_id: Uuid) {
    sqlx::query("DELETE FROM teaching_contexts WHERE id = $1")
        .bind(context_id)
        .execute(pool)
        .await
        .unwrap();
}

async fn make_batch_activity_available(pool: &PgPool, context_id: Uuid, activity_id: Uuid) {
    let (model_id, category_id): (Uuid, Uuid) = sqlx::query_as(
        r#"SELECT model.id, category.id FROM pedagogical_models AS model
           INNER JOIN activity_categories AS category ON category.model_id = model.id
           WHERE model.code = 'ADDIE' ORDER BY category.sort_order LIMIT 1"#,
    )
    .fetch_one(pool)
    .await
    .unwrap();
    let (period_id, group_id): (Uuid, Uuid) =
        sqlx::query_as("SELECT academic_period_id, group_id FROM teaching_contexts WHERE id = $1")
            .bind(context_id)
            .fetch_one(pool)
            .await
            .unwrap();
    sqlx::query("INSERT INTO activity_catalog_entries (activity_id, model_id, category_id) VALUES ($1, $2, $3)")
        .bind(activity_id).bind(model_id).bind(category_id).execute(pool).await.unwrap();
    sqlx::query("INSERT INTO activity_availabilities (activity_id, academic_period_id, group_id) VALUES ($1, $2, $3)")
        .bind(activity_id).bind(period_id).bind(group_id).execute(pool).await.unwrap();
}

async fn delete_batch_activity_relations(pool: &PgPool, activity_id: Uuid) {
    sqlx::query("DELETE FROM activity_availabilities WHERE activity_id = $1")
        .bind(activity_id)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM activity_catalog_entries WHERE activity_id = $1")
        .bind(activity_id)
        .execute(pool)
        .await
        .unwrap();
}

fn json_request(value: Value) -> Request<Body> {
    Request::post("/activity-events/batch")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {VALID_TOKEN}"))
        .body(Body::from(value.to_string()))
        .unwrap()
}

fn authenticated_get(uri: &str) -> Request<Body> {
    Request::get(uri)
        .header("authorization", format!("Bearer {VALID_TOKEN}"))
        .body(Body::empty())
        .unwrap()
}

fn authenticated_json_request(method: &str, uri: &str, value: Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {VALID_TOKEN}"))
        .body(Body::from(value.to_string()))
        .unwrap()
}

async fn response_json(response: axum::response::Response) -> Value {
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}

async fn delete_session(pool: &PgPool, session_id: Uuid) {
    sqlx::query("DELETE FROM activity_sessions WHERE id = $1")
        .bind(session_id)
        .execute(pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn batch_route_rejects_unknown_event_type() {
    let response = test_router()
        .oneshot(
            Request::post("/activity-events/batch")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::from(
                    r#"{
                        "events":[{
                            "event_id":"6ba7b811-9dad-11d1-80b4-00c04fd430c8",
                            "session_id":"6ba7b812-9dad-11d1-80b4-00c04fd430c8",
                            "device_id":"device-1",
                            "sequence_number":1,
                            "occurred_at":"2026-08-12T14:00:00Z",
                            "event_type":"UnknownEvent"
                        }]
                    }"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn unknown_route_returns_not_found() {
    let response = test_router()
        .oneshot(Request::get("/unknown").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let body = response_json(response).await;
    assert_eq!(body["error"], "Route not found.");
}

#[tokio::test]
async fn framework_rejections_use_the_standard_json_error_shape() {
    let invalid_json = test_router()
        .oneshot(
            Request::post("/activity-events/batch")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::from("{"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(invalid_json.status(), StatusCode::BAD_REQUEST);
    assert!(response_json(invalid_json).await["error"].is_string());

    let invalid_path = test_router()
        .oneshot(authenticated_get("/activity-sessions/not-a-uuid"))
        .await
        .unwrap();
    assert_eq!(invalid_path.status(), StatusCode::BAD_REQUEST);
    assert!(response_json(invalid_path).await["error"].is_string());

    let invalid_query = test_router()
        .oneshot(authenticated_get(
            "/activity-definitions?active=not-a-boolean",
        ))
        .await
        .unwrap();
    assert_eq!(invalid_query.status(), StatusCode::BAD_REQUEST);
    assert!(response_json(invalid_query).await["error"].is_string());
}

#[tokio::test]
async fn health_route_returns_ok_without_database_access() {
    let response = test_router()
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn batch_route_requires_bearer_token() {
    let response = test_router()
        .oneshot(
            Request::post("/activity-events/batch")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"events":[]}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn batch_route_requires_teacher_or_admin_permission() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://localhost/activity_tracking_router_test")
        .unwrap();
    let router = create_router(app_state(pool, Uuid::new_v4(), Vec::new()));

    let response = router
        .oneshot(json_request(json!({ "events": [] })))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn batch_route_accepts_cors_preflight_for_configured_origin() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://localhost/activity_tracking_router_test")
        .unwrap();
    let router = create_router_with_allowed_origin(
        app_state(
            pool,
            Uuid::new_v4(),
            vec![TEACHER_PERMISSION_ID.to_string()],
        ),
        "http://localhost:5173",
    );

    let response = router
        .oneshot(
            Request::builder()
                .method("OPTIONS")
                .uri("/activity-events/batch")
                .header("origin", "http://localhost:5173")
                .header("access-control-request-method", "POST")
                .header(
                    "access-control-request-headers",
                    "content-type,authorization",
                )
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()["access-control-allow-origin"],
        "http://localhost:5173"
    );
    assert!(
        response.headers()["access-control-allow-methods"]
            .to_str()
            .unwrap()
            .contains("POST")
    );
    assert!(
        response.headers()["access-control-allow-headers"]
            .to_str()
            .unwrap()
            .contains("content-type")
    );
    assert!(
        response.headers()["access-control-allow-headers"]
            .to_str()
            .unwrap()
            .contains("authorization")
    );
}

#[tokio::test]
async fn batch_route_persists_a_valid_batch() {
    let teacher_id = Uuid::new_v4();
    let (pool, router) = postgres_test_context(teacher_id).await;
    let teaching_context_id = create_batch_test_context(&pool, teacher_id).await;
    let session_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();
    let activity_definition_id = Uuid::new_v4();
    let device_id = format!("test-http-{}", Uuid::new_v4());
    let started_at = Utc::now();
    let activity_started_at = started_at + Duration::minutes(5);
    let completed_at = started_at + Duration::minutes(35);

    sqlx::query(
        r#"
        INSERT INTO activity_definitions
            (id, code, name, active, created_at, updated_at)
        VALUES
            ($1, $2, $3, true, $4, $4)
        "#,
    )
    .bind(activity_definition_id)
    .bind(format!("test-http-{}", activity_definition_id))
    .bind("HTTP integration test activity")
    .bind(started_at)
    .execute(&pool)
    .await
    .unwrap();
    make_batch_activity_available(&pool, teaching_context_id, activity_definition_id).await;

    let request = json!({
        "events": [
            {
                "event_id": Uuid::new_v4(),
                "session_id": session_id,
                "device_id": device_id,
                "sequence_number": 1,
                "occurred_at": started_at,
                "event_type": "SessionStarted",
                "teaching_context_id": teaching_context_id
            },
            {
                "event_id": Uuid::new_v4(),
                "session_id": session_id,
                "device_id": device_id,
                "sequence_number": 2,
                "occurred_at": activity_started_at,
                "event_type": "ActivityStarted",
                "segment_id": segment_id,
                "activity_definition_id": activity_definition_id
            },
            {
                "event_id": Uuid::new_v4(),
                "session_id": session_id,
                "device_id": device_id,
                "sequence_number": 3,
                "occurred_at": completed_at,
                "event_type": "SessionCompleted"
            }
        ]
    });

    let response = router.oneshot(json_request(request)).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let body = response_json(response).await;
    assert_eq!(body["accepted"].as_array().unwrap().len(), 3);
    assert_eq!(body["ignored"].as_array().unwrap().len(), 0);
    assert_eq!(body["rejected"].as_array().unwrap().len(), 0);

    let session: (Uuid, String, Option<i64>) = sqlx::query_as(
        "SELECT teacher_id, state, total_duration_seconds FROM activity_sessions WHERE id = $1",
    )
    .bind(session_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let segment_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM activity_segments WHERE session_id = $1")
            .bind(session_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let event_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM activity_events WHERE session_id = $1")
            .bind(session_id)
            .fetch_one(&pool)
            .await
            .unwrap();

    assert_eq!(session.0, teacher_id);
    assert_eq!(session.1, "Completed");
    assert_eq!(session.2, Some(30 * 60));
    assert_eq!(segment_count, 1);
    assert_eq!(event_count, 3);

    delete_session(&pool, session_id).await;
    delete_batch_test_context(&pool, teaching_context_id).await;
    delete_batch_activity_relations(&pool, activity_definition_id).await;
    sqlx::query("DELETE FROM activity_definitions WHERE id = $1")
        .bind(activity_definition_id)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn batch_route_returns_ignored_when_event_id_is_repeated() {
    let teacher_id = Uuid::new_v4();
    let (pool, router) = postgres_test_context(teacher_id).await;
    let teaching_context_id = create_batch_test_context(&pool, teacher_id).await;
    let session_id = Uuid::new_v4();
    let event_id = Uuid::new_v4();
    let device_id = format!("test-http-{}", Uuid::new_v4());
    let started_at = Utc::now();
    let request = json!({
        "events": [{
            "event_id": event_id,
            "session_id": session_id,
            "device_id": device_id,
            "sequence_number": 1,
            "occurred_at": started_at,
            "event_type": "SessionStarted",
            "teaching_context_id": teaching_context_id
        }]
    });

    let first = router
        .clone()
        .oneshot(json_request(request.clone()))
        .await
        .unwrap();
    let second = router.oneshot(json_request(request)).await.unwrap();

    assert_eq!(first.status(), StatusCode::OK);
    assert_eq!(second.status(), StatusCode::OK);

    let body = response_json(second).await;
    assert_eq!(body["accepted"].as_array().unwrap().len(), 0);
    assert_eq!(body["ignored"], json!([event_id]));

    let event_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM activity_events WHERE id = $1")
        .bind(event_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(event_count, 1);

    delete_session(&pool, session_id).await;
    delete_batch_test_context(&pool, teaching_context_id).await;
}

#[tokio::test]
async fn batch_route_returns_bad_request_and_rolls_back_invalid_batch() {
    let teacher_id = Uuid::new_v4();
    let (pool, router) = postgres_test_context(teacher_id).await;
    let teaching_context_id = create_batch_test_context(&pool, teacher_id).await;
    let session_id = Uuid::new_v4();
    let device_id = format!("test-http-{}", Uuid::new_v4());
    let started_at = Utc::now();
    let request = json!({
        "events": [
            {
                "event_id": Uuid::new_v4(),
                "session_id": session_id,
                "device_id": device_id,
                "sequence_number": 1,
                "occurred_at": started_at,
                "event_type": "SessionStarted",
                "teaching_context_id": teaching_context_id
            },
            {
                "event_id": Uuid::new_v4(),
                "session_id": session_id,
                "device_id": device_id,
                "sequence_number": 2,
                "occurred_at": started_at + Duration::minutes(1),
                "event_type": "ActivityDeleted",
                "segment_id": Uuid::new_v4()
            }
        ]
    });

    let response = router.oneshot(json_request(request)).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let body = response_json(response).await;
    assert!(!body["error"].as_str().unwrap().is_empty());

    let session_exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM activity_sessions WHERE id = $1)")
            .bind(session_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let event_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM activity_events WHERE session_id = $1")
            .bind(session_id)
            .fetch_one(&pool)
            .await
            .unwrap();

    assert!(!session_exists);
    delete_batch_test_context(&pool, teaching_context_id).await;
    assert_eq!(event_count, 0);
}

#[tokio::test]
async fn activity_session_routes_enforce_teacher_scope_and_allow_admin_access() {
    let teacher_id = Uuid::new_v4();
    let other_teacher_id = Uuid::new_v4();
    let (pool, teacher_router) = postgres_test_context(teacher_id).await;
    let active_session_id = Uuid::new_v4();
    let completed_session_id = Uuid::new_v4();
    let other_session_id = Uuid::new_v4();
    let definition_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();
    let event_id = Uuid::new_v4();
    let device_id = format!("http-query-device-{}", Uuid::new_v4());
    let started_at = Utc::now() - Duration::hours(2);
    let active_started_at = Utc::now() - Duration::minutes(10);

    sqlx::query("INSERT INTO teachers (id, email) VALUES ($1, $2), ($3, $4)")
        .bind(teacher_id)
        .bind("session.teacher@example.com")
        .bind(other_teacher_id)
        .bind("other.teacher@example.com")
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query(
        r#"
        INSERT INTO activity_definitions
            (id, code, name, active, created_at, updated_at)
        VALUES ($1, $2, 'HTTP query activity', true, $3, $3)
        "#,
    )
    .bind(definition_id)
    .bind(format!("http-query-{definition_id}"))
    .bind(started_at)
    .execute(&pool)
    .await
    .unwrap();

    for (id, owner, state, start, end, duration) in [
        (
            completed_session_id,
            teacher_id,
            "Completed",
            started_at,
            Some(started_at + Duration::hours(1)),
            Some(3600_i64),
        ),
        (
            active_session_id,
            teacher_id,
            "Started",
            active_started_at,
            None,
            None,
        ),
        (
            other_session_id,
            other_teacher_id,
            "Completed",
            started_at + Duration::minutes(5),
            Some(started_at + Duration::minutes(35)),
            Some(1800_i64),
        ),
    ] {
        sqlx::query(
            r#"
            INSERT INTO activity_sessions
                (id, teacher_id, teaching_context_id, state, started_at, ended_at,
                 total_duration_seconds, version, created_at, updated_at)
            VALUES ($1, $2, '00000000-0000-0000-0000-000000000000',
                    $3, $4, $5, $6, 1, $4, $4)
            "#,
        )
        .bind(id)
        .bind(owner)
        .bind(state)
        .bind(start)
        .bind(end)
        .bind(duration)
        .execute(&pool)
        .await
        .unwrap();
    }

    sqlx::query(
        r#"
        INSERT INTO activity_segments
            (id, session_id, activity_definition_id, started_at, ended_at,
             notes, version, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, 'HTTP detail notes', 1, $4, $5)
        "#,
    )
    .bind(segment_id)
    .bind(completed_session_id)
    .bind(definition_id)
    .bind(started_at)
    .bind(started_at + Duration::hours(1))
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        r#"
        INSERT INTO activity_events
            (id, session_id, device_id, sequence_number, event_type,
             occurred_at, payload_json, metadata_json, created_at)
        VALUES ($1, $2, $3, 1, 'SessionStarted',
                $4, '{}'::jsonb, '{}'::jsonb, $4)
        "#,
    )
    .bind(event_id)
    .bind(completed_session_id)
    .bind(device_id)
    .bind(started_at)
    .execute(&pool)
    .await
    .unwrap();

    let history_response = teacher_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/activity-sessions?teacher_id={other_teacher_id}&limit=20&offset=0"
        )))
        .await
        .unwrap();
    assert_eq!(history_response.status(), StatusCode::OK);
    let history = response_json(history_response).await;
    assert_eq!(history.as_array().unwrap().len(), 2);
    assert!(history.as_array().unwrap().iter().all(|session| {
        session["teacher_id"] == teacher_id.to_string()
            && session["teacher_email"] == "session.teacher@example.com"
    }));
    assert!(
        history
            .as_array()
            .unwrap()
            .iter()
            .all(|session| session["id"] != json!(other_session_id))
    );

    let invalid_query_response = teacher_router
        .clone()
        .oneshot(authenticated_get("/activity-sessions?limit=101"))
        .await
        .unwrap();
    assert_eq!(invalid_query_response.status(), StatusCode::BAD_REQUEST);

    let active_response = teacher_router
        .clone()
        .oneshot(authenticated_get("/activity-sessions/active"))
        .await
        .unwrap();
    assert_eq!(active_response.status(), StatusCode::OK);
    let active = response_json(active_response).await;
    assert_eq!(active["id"], active_session_id.to_string());
    assert_eq!(active["teacher_id"], teacher_id.to_string());
    assert_eq!(active["teaching_context_id"], Uuid::nil().to_string());
    assert_eq!(active["state"], "Started");
    assert_eq!(active["version"], 1);
    assert!(active["period"].is_object());
    assert!(active["course"].is_object());
    assert!(active["group"].is_object());
    assert_eq!(active["segments"], json!([]));
    assert_eq!(active["events"], json!([]));

    let detail_response = teacher_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/activity-sessions/{completed_session_id}"
        )))
        .await
        .unwrap();
    assert_eq!(detail_response.status(), StatusCode::OK);
    let detail = response_json(detail_response).await;
    assert_eq!(detail["teacher_email"], "session.teacher@example.com");
    assert_eq!(
        detail["segments"][0]["activity_name"],
        "HTTP query activity"
    );
    assert_eq!(detail["events"][0]["id"], event_id.to_string());

    let forbidden_response = teacher_router
        .oneshot(authenticated_get(&format!(
            "/activity-sessions/{other_session_id}"
        )))
        .await
        .unwrap();
    assert_eq!(forbidden_response.status(), StatusCode::FORBIDDEN);

    let admin_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![ADMIN_PERMISSION_ID.to_string()],
    ));
    let admin_history_response = admin_router
        .clone()
        .oneshot(authenticated_get("/activity-sessions"))
        .await
        .unwrap();
    assert_eq!(admin_history_response.status(), StatusCode::OK);
    let admin_history = response_json(admin_history_response).await;
    assert!(
        admin_history
            .as_array()
            .unwrap()
            .iter()
            .any(|session| session["id"] == json!(other_session_id))
    );

    let admin_filtered_response = admin_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/activity-sessions?teacher_id={other_teacher_id}"
        )))
        .await
        .unwrap();
    assert_eq!(admin_filtered_response.status(), StatusCode::OK);
    let admin_filtered = response_json(admin_filtered_response).await;
    assert_eq!(admin_filtered.as_array().unwrap().len(), 1);
    assert_eq!(admin_filtered[0]["id"], other_session_id.to_string());
    assert_eq!(
        admin_filtered[0]["teacher_id"],
        other_teacher_id.to_string()
    );

    let admin_detail_response = admin_router
        .oneshot(authenticated_get(&format!(
            "/activity-sessions/{other_session_id}"
        )))
        .await
        .unwrap();
    assert_eq!(admin_detail_response.status(), StatusCode::OK);

    sqlx::query("DELETE FROM teachers WHERE id = ANY($1)")
        .bind(vec![teacher_id, other_teacher_id])
        .execute(&pool)
        .await
        .unwrap();

    sqlx::query("DELETE FROM activity_sessions WHERE id = ANY($1)")
        .bind(vec![
            active_session_id,
            completed_session_id,
            other_session_id,
        ])
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM activity_definitions WHERE id = $1")
        .bind(definition_id)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn teacher_route_is_admin_only_and_idempotently_updates_email() {
    let actor_id = Uuid::new_v4();
    let teacher_id = Uuid::new_v4();
    let (pool, teacher_router) = postgres_test_context(actor_id).await;
    let admin_router = create_router(app_state(
        pool.clone(),
        actor_id,
        vec![ADMIN_PERMISSION_ID.to_string()],
    ));

    let forbidden_list = teacher_router
        .clone()
        .oneshot(authenticated_get("/teachers"))
        .await
        .unwrap();
    assert_eq!(forbidden_list.status(), StatusCode::FORBIDDEN);

    let forbidden = teacher_router
        .oneshot(authenticated_json_request(
            "PUT",
            &format!("/teachers/{teacher_id}"),
            json!({ "email": "teacher@example.com" }),
        ))
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);

    let created = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PUT",
            &format!("/teachers/{teacher_id}"),
            json!({ "email": " Teacher@Example.COM " }),
        ))
        .await
        .unwrap();
    assert_eq!(created.status(), StatusCode::OK);
    let created = response_json(created).await;
    assert_eq!(created["id"], teacher_id.to_string());
    assert_eq!(created["email"], "teacher@example.com");

    let updated = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PUT",
            &format!("/teachers/{teacher_id}"),
            json!({ "email": "updated@example.com" }),
        ))
        .await
        .unwrap();
    assert_eq!(updated.status(), StatusCode::OK);
    assert_eq!(response_json(updated).await["email"], "updated@example.com");

    let listed = admin_router
        .oneshot(authenticated_get("/teachers"))
        .await
        .unwrap();
    assert_eq!(listed.status(), StatusCode::OK);
    let listed = response_json(listed).await;
    let teacher = listed
        .as_array()
        .unwrap()
        .iter()
        .find(|teacher| teacher["id"] == teacher_id.to_string())
        .unwrap();
    assert_eq!(teacher["email"], "updated@example.com");

    let stored_email: String = sqlx::query_scalar("SELECT email FROM teachers WHERE id = $1")
        .bind(teacher_id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(stored_email, "updated@example.com");

    sqlx::query("DELETE FROM teachers WHERE id = $1")
        .bind(teacher_id)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn activity_definition_routes_enforce_permissions_and_catalog_rules() {
    dotenvy::dotenv().ok();
    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to the PostgreSQL test database");
    let teacher_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));
    let admin_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![ADMIN_PERMISSION_ID.to_string()],
    ));
    let code = format!("HTTP_{}", Uuid::new_v4().simple()).to_uppercase();
    let category_id: Uuid = sqlx::query_scalar(
        r#"
        SELECT category.id
        FROM activity_categories AS category
        INNER JOIN pedagogical_models AS model ON model.id = category.model_id
        WHERE model.code = 'ADDIE' AND category.code = 'ANALYSIS'
        "#,
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let teacher_create_response = teacher_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/activity-definitions",
            json!({ "code": code, "name": "Forbidden teacher creation", "category_id": category_id }),
        ))
        .await
        .unwrap();
    assert_eq!(teacher_create_response.status(), StatusCode::FORBIDDEN);

    let invalid_code = format!("INVALID_{}", Uuid::new_v4().simple()).to_uppercase();
    let invalid_category_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/activity-definitions",
            json!({
                "code": invalid_code,
                "name": "Invalid category",
                "category_id": Uuid::new_v4()
            }),
        ))
        .await
        .unwrap();
    assert_eq!(invalid_category_response.status(), StatusCode::NOT_FOUND);
    let invalid_persisted: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM activity_definitions WHERE code = $1)")
            .bind(&invalid_code)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!invalid_persisted);

    let create_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/activity-definitions",
            json!({
                "code": code,
                "name": "HTTP catalog activity",
                "description": "Created by the HTTP integration test",
                "category_id": category_id
            }),
        ))
        .await
        .unwrap();
    assert_eq!(create_response.status(), StatusCode::CREATED);
    let created = response_json(create_response).await;
    let definition_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    assert_eq!(created["active"], true);

    let duplicate_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/activity-definitions",
            json!({ "code": code, "name": "Duplicated activity", "category_id": category_id }),
        ))
        .await
        .unwrap();
    assert_eq!(duplicate_response.status(), StatusCode::CONFLICT);

    let teacher_list_response = teacher_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/activity-definitions?active=false&search={code}"
        )))
        .await
        .unwrap();
    assert_eq!(teacher_list_response.status(), StatusCode::OK);
    assert_eq!(
        response_json(teacher_list_response)
            .await
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let update_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PUT",
            &format!("/activity-definitions/{definition_id}"),
            json!({
                "code": code,
                "name": "Updated HTTP catalog activity",
                "description": null
            }),
        ))
        .await
        .unwrap();
    assert_eq!(update_response.status(), StatusCode::OK);
    assert_eq!(
        response_json(update_response).await["name"],
        "Updated HTTP catalog activity"
    );

    let status_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            &format!("/activity-definitions/{definition_id}/status"),
            json!({ "active": false }),
        ))
        .await
        .unwrap();
    assert_eq!(status_response.status(), StatusCode::OK);
    assert_eq!(response_json(status_response).await["active"], false);

    let teacher_detail_response = teacher_router
        .oneshot(authenticated_get(&format!(
            "/activity-definitions/{definition_id}"
        )))
        .await
        .unwrap();
    assert_eq!(teacher_detail_response.status(), StatusCode::NOT_FOUND);

    let admin_list_response = admin_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/activity-definitions?active=false&search={code}"
        )))
        .await
        .unwrap();
    assert_eq!(admin_list_response.status(), StatusCode::OK);
    assert_eq!(
        response_json(admin_list_response)
            .await
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let session_id = Uuid::new_v4();
    let segment_id = Uuid::new_v4();
    let teacher_id = Uuid::new_v4();
    let started_at = Utc::now();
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
    .bind(started_at)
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
    .bind(segment_id)
    .bind(session_id)
    .bind(definition_id)
    .bind(started_at)
    .execute(&pool)
    .await
    .unwrap();

    let conflict_response = admin_router
        .clone()
        .oneshot(
            Request::delete(format!("/activity-definitions/{definition_id}"))
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(conflict_response.status(), StatusCode::CONFLICT);

    delete_session(&pool, session_id).await;
    sqlx::query("DELETE FROM activity_catalog_entries WHERE activity_id = $1")
        .bind(definition_id)
        .execute(&pool)
        .await
        .unwrap();
    let delete_response = admin_router
        .oneshot(
            Request::delete(format!("/activity-definitions/{definition_id}"))
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(delete_response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn onboarding_routes_use_authenticated_teacher_and_complete_idempotently() {
    let teacher_id = Uuid::new_v4();
    let (pool, router) = postgres_test_context(teacher_id).await;

    let get_response = router
        .clone()
        .oneshot(authenticated_get("/users/me/onboarding"))
        .await
        .unwrap();
    assert_eq!(get_response.status(), StatusCode::OK);
    let pending = response_json(get_response).await;
    assert_eq!(pending["teacher_id"], teacher_id.to_string());
    assert_eq!(pending["status"], "Pending");
    assert_eq!(pending["completed_at"], Value::Null);

    let pending_patch_response = router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            "/users/me/onboarding",
            json!({ "status": "Pending" }),
        ))
        .await
        .unwrap();
    assert_eq!(pending_patch_response.status(), StatusCode::BAD_REQUEST);

    let injected_teacher_response = router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            "/users/me/onboarding",
            json!({ "status": "Completed", "teacher_id": Uuid::new_v4() }),
        ))
        .await
        .unwrap();
    assert_eq!(
        injected_teacher_response.status(),
        StatusCode::UNPROCESSABLE_ENTITY
    );

    let complete_response = router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            "/users/me/onboarding",
            json!({ "status": "Completed" }),
        ))
        .await
        .unwrap();
    assert_eq!(complete_response.status(), StatusCode::OK);
    let completed = response_json(complete_response).await;
    assert_eq!(completed["teacher_id"], teacher_id.to_string());
    assert_eq!(completed["status"], "Completed");
    assert!(completed["completed_at"].is_string());

    let repeated_response = router
        .oneshot(authenticated_json_request(
            "PATCH",
            "/users/me/onboarding",
            json!({ "status": "Completed" }),
        ))
        .await
        .unwrap();
    assert_eq!(repeated_response.status(), StatusCode::OK);
    let repeated = response_json(repeated_response).await;
    assert_eq!(repeated["completed_at"], completed["completed_at"]);

    let stored_teacher_id: Uuid =
        sqlx::query_scalar("SELECT teacher_id FROM teacher_onboarding WHERE teacher_id = $1")
            .bind(teacher_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stored_teacher_id, teacher_id);

    sqlx::query("DELETE FROM teacher_onboarding WHERE teacher_id = $1")
        .bind(teacher_id)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn onboarding_routes_require_teacher_permission() {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://localhost/activity_tracking_router_test")
        .unwrap();
    let router = create_router(app_state(pool, Uuid::new_v4(), Vec::new()));

    let response = router
        .oneshot(authenticated_get("/users/me/onboarding"))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn activity_suggestion_routes_enforce_scope_review_and_cancellation() {
    dotenvy::dotenv().ok();
    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to the PostgreSQL test database");
    let teacher_id = Uuid::new_v4();
    let other_teacher_id = Uuid::new_v4();
    let admin_id = Uuid::new_v4();
    let teacher_router = create_router(app_state(
        pool.clone(),
        teacher_id,
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));
    let other_teacher_router = create_router(app_state(
        pool.clone(),
        other_teacher_id,
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));
    let admin_router = create_router(app_state(
        pool.clone(),
        admin_id,
        vec![ADMIN_PERMISSION_ID.to_string()],
    ));
    sqlx::query("INSERT INTO teachers (id, email) VALUES ($1, $2)")
        .bind(teacher_id)
        .bind("suggestion.teacher@example.com")
        .execute(&pool)
        .await
        .unwrap();
    let category_id: Uuid = sqlx::query_scalar(
        r#"
        SELECT category.id FROM activity_categories AS category
        INNER JOIN pedagogical_models AS model ON model.id = category.model_id
        WHERE model.code = 'ADDIE' AND category.code = 'ANALYSIS'
        "#,
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let period_type_id: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_period_types (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("HTTP_SUG_TYPE_{unique}"))
    .bind(format!("HTTP suggestion type {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let period_id: Uuid = sqlx::query_scalar("INSERT INTO academic_periods (code, label, academic_period_type_id, start_date, end_date) VALUES ($1, $2, $3, CURRENT_DATE - 1, CURRENT_DATE + 1) RETURNING id")
        .bind(format!("HTTP_SUG_PERIOD_{unique}"))
        .bind(format!("HTTP suggestion period {unique}"))
        .bind(period_type_id).fetch_one(&pool).await.unwrap();
    let course_id: Uuid =
        sqlx::query_scalar("INSERT INTO courses (code, name) VALUES ($1, $2) RETURNING id")
            .bind(format!("HTTP_SUG_COURSE_{unique}"))
            .bind(format!("HTTP suggestion course {unique}"))
            .fetch_one(&pool)
            .await
            .unwrap();
    let group_id: Uuid = sqlx::query_scalar(
        "INSERT INTO groups (course_id, code, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(course_id)
    .bind(format!("HTTP_SUG_GROUP_{unique}"))
    .bind(format!("HTTP suggestion group {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let teaching_context_id: Uuid = sqlx::query_scalar(
        "INSERT INTO teaching_contexts (teacher_id, academic_period_id, group_id) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(teacher_id)
    .bind(period_id)
    .bind(group_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let foreign_context = other_teacher_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/activity-suggestions",
            json!({
                "category_id": category_id,
                "teaching_context_id": teaching_context_id,
                "proposed_name": "Foreign context"
            }),
        ))
        .await
        .unwrap();
    assert_eq!(foreign_context.status(), StatusCode::NOT_FOUND);

    let create_response = teacher_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/activity-suggestions",
            json!({
                "category_id": category_id,
                "teaching_context_id": teaching_context_id,
                "proposed_name": "Suggested from HTTP",
                "proposed_description": "HTTP lifecycle"
            }),
        ))
        .await
        .unwrap();
    assert_eq!(create_response.status(), StatusCode::CREATED);
    let created = response_json(create_response).await;
    let suggestion_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    assert_eq!(created["teacher_id"], teacher_id.to_string());
    assert_eq!(created["teacher_email"], "suggestion.teacher@example.com");
    assert_eq!(
        created["teaching_context_id"],
        teaching_context_id.to_string()
    );
    assert_eq!(created["category"]["id"], category_id.to_string());
    assert_eq!(created["model"]["code"], "ADDIE");
    assert_eq!(created["status"], "Pending");

    let scoped_list = teacher_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/activity-suggestions?teacher_id={other_teacher_id}&status=Pending"
        )))
        .await
        .unwrap();
    assert_eq!(scoped_list.status(), StatusCode::OK);
    assert!(
        response_json(scoped_list)
            .await
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["teacher_id"] == teacher_id.to_string())
    );

    let forbidden_detail = other_teacher_router
        .oneshot(authenticated_get(&format!(
            "/activity-suggestions/{suggestion_id}"
        )))
        .await
        .unwrap();
    assert_eq!(forbidden_detail.status(), StatusCode::FORBIDDEN);

    let update_response = teacher_router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            &format!("/activity-suggestions/{suggestion_id}"),
            json!({ "proposed_name": "Updated suggestion", "proposed_description": null }),
        ))
        .await
        .unwrap();
    assert_eq!(update_response.status(), StatusCode::OK);

    let forbidden_review = teacher_router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            &format!("/activity-suggestions/{suggestion_id}/review"),
            json!({ "status": "Rejected", "review_comment": "Not allowed" }),
        ))
        .await
        .unwrap();
    assert_eq!(forbidden_review.status(), StatusCode::FORBIDDEN);

    let code = format!("HTTP_SUGGESTION_{}", Uuid::new_v4().simple()).to_uppercase();
    let review_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            &format!("/activity-suggestions/{suggestion_id}/review"),
            json!({
                "status": "Approved",
                "review_comment": "Approved by HTTP test",
                "code": code,
                "name": "Approved HTTP activity",
                "description": null
            }),
        ))
        .await
        .unwrap();
    assert_eq!(review_response.status(), StatusCode::OK);
    let approved = response_json(review_response).await;
    assert_eq!(approved["status"], "Approved");
    assert_eq!(approved["reviewed_by"], admin_id.to_string());
    let definition_id =
        Uuid::parse_str(approved["created_activity_definition_id"].as_str().unwrap()).unwrap();
    let classified: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM activity_catalog_entries WHERE activity_id = $1 AND category_id = $2)",
    )
    .bind(definition_id)
    .bind(category_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(classified);
    let available: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM activity_availabilities WHERE activity_id = $1 AND academic_period_id = $2 AND group_id = $3)",
    )
    .bind(definition_id)
    .bind(period_id)
    .bind(group_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(available);

    let cancel_response = teacher_router
        .oneshot(
            Request::delete(format!("/activity-suggestions/{suggestion_id}"))
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cancel_response.status(), StatusCode::NO_CONTENT);

    let admin_detail = admin_router
        .oneshot(authenticated_get(&format!(
            "/activity-suggestions/{suggestion_id}"
        )))
        .await
        .unwrap();
    assert_eq!(admin_detail.status(), StatusCode::OK);
    let cancelled = response_json(admin_detail).await;
    assert_eq!(cancelled["status"], "Cancelled");
    assert_eq!(cancelled["created_activity_definition_id"], Value::Null);
    let definition_exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM activity_definitions WHERE id = $1)")
            .bind(definition_id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!definition_exists);

    sqlx::query("DELETE FROM activity_suggestions WHERE id = $1")
        .bind(suggestion_id)
        .execute(&pool)
        .await
        .unwrap();
    for (sql, id) in [
        (
            "DELETE FROM teaching_contexts WHERE id = $1",
            teaching_context_id,
        ),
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
    sqlx::query("DELETE FROM teachers WHERE id = $1")
        .bind(teacher_id)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn activity_availability_routes_require_admin_and_support_lifecycle() {
    dotenvy::dotenv().ok();
    let database_url =
        std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be defined");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .unwrap();
    let teacher_id = Uuid::new_v4();
    let teacher_router = create_router(app_state(
        pool.clone(),
        teacher_id,
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));
    let other_teacher_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![TEACHER_PERMISSION_ID.to_string()],
    ));
    let admin_router = create_router(app_state(
        pool.clone(),
        Uuid::new_v4(),
        vec![ADMIN_PERMISSION_ID.to_string()],
    ));
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let period_type_id: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_period_types (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("HTTP_AV_TYPE_{unique}"))
    .bind(format!("HTTP availability type {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let period_id: Uuid = sqlx::query_scalar("INSERT INTO academic_periods (code, label, academic_period_type_id, start_date, end_date) VALUES ($1, $2, $3, '2098-01-01', '2098-06-30') RETURNING id")
        .bind(format!("HTTP_AV_PERIOD_{unique}"))
        .bind(format!("HTTP availability period {unique}"))
        .bind(period_type_id).fetch_one(&pool).await.unwrap();
    let course_id: Uuid =
        sqlx::query_scalar("INSERT INTO courses (code, name) VALUES ($1, $2) RETURNING id")
            .bind(format!("HTTP_AV_COURSE_{unique}"))
            .bind(format!("HTTP availability course {unique}"))
            .fetch_one(&pool)
            .await
            .unwrap();
    let group_id: Uuid = sqlx::query_scalar(
        "INSERT INTO groups (course_id, code, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(course_id)
    .bind(format!("HTTP_AV_GROUP_{unique}"))
    .bind(format!("HTTP availability group {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    let category: (Uuid, Uuid) = sqlx::query_as("SELECT category.id, category.model_id FROM activity_categories AS category INNER JOIN pedagogical_models AS model ON model.id = category.model_id WHERE category.active AND model.active LIMIT 1")
        .fetch_one(&pool).await.unwrap();
    let activity_id: Uuid = sqlx::query_scalar(
        "INSERT INTO activity_definitions (code, name) VALUES ($1, $2) RETURNING id",
    )
    .bind(format!("HTTP_AV_ACTIVITY_{unique}"))
    .bind(format!("HTTP availability activity {unique}"))
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO activity_catalog_entries (activity_id, model_id, category_id) VALUES ($1, $2, $3)")
        .bind(activity_id).bind(category.1).bind(category.0).execute(&pool).await.unwrap();

    let payload = json!({
        "activity_id": activity_id,
        "academic_period_id": period_id,
        "group_id": group_id
    });
    let forbidden = teacher_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/activity-availabilities",
            payload.clone(),
        ))
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);

    let created_response = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "POST",
            "/activity-availabilities",
            payload,
        ))
        .await
        .unwrap();
    assert_eq!(created_response.status(), StatusCode::CREATED);
    let created = response_json(created_response).await;
    let availability_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    let context_id: Uuid = sqlx::query_scalar(
        "INSERT INTO teaching_contexts (teacher_id, academic_period_id, group_id) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(teacher_id)
    .bind(period_id)
    .bind(group_id)
    .fetch_one(&pool)
    .await
    .unwrap();

    let contextual_response = teacher_router
        .oneshot(authenticated_get(&format!(
            "/activity-definitions?teaching_context_id={context_id}&category_id={}",
            category.0
        )))
        .await
        .unwrap();
    assert_eq!(contextual_response.status(), StatusCode::OK);
    let contextual = response_json(contextual_response).await;
    assert_eq!(contextual["limit"], 20);
    assert_eq!(contextual["offset"], 0);
    assert_eq!(contextual["items"][0]["id"], activity_id.to_string());
    assert_eq!(
        contextual["items"][0]["model"]["id"],
        category.1.to_string()
    );
    assert_eq!(
        contextual["items"][0]["category"]["id"],
        category.0.to_string()
    );

    let foreign_context = other_teacher_router
        .oneshot(authenticated_get(&format!(
            "/activity-definitions?teaching_context_id={context_id}"
        )))
        .await
        .unwrap();
    assert_eq!(foreign_context.status(), StatusCode::FORBIDDEN);

    let listed = admin_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/activity-availabilities?course_id={course_id}&group_id={group_id}"
        )))
        .await
        .unwrap();
    assert_eq!(listed.status(), StatusCode::OK);
    assert!(
        response_json(listed)
            .await
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["id"] == availability_id.to_string())
    );

    let inactive = admin_router
        .clone()
        .oneshot(authenticated_json_request(
            "PATCH",
            &format!("/activity-availabilities/{availability_id}/status"),
            json!({ "active": false }),
        ))
        .await
        .unwrap();
    assert_eq!(inactive.status(), StatusCode::OK);
    assert_eq!(response_json(inactive).await["active"], false);

    let hidden = admin_router
        .clone()
        .oneshot(authenticated_get(&format!(
            "/activity-definitions?teaching_context_id={context_id}"
        )))
        .await
        .unwrap();
    assert!(
        response_json(hidden).await["items"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let deleted = admin_router
        .oneshot(
            Request::delete(format!("/activity-availabilities/{availability_id}"))
                .header("authorization", format!("Bearer {VALID_TOKEN}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);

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
