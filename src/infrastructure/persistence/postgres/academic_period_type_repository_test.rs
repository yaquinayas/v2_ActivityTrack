use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    application::academic::academic_period_type_repository::{
        AcademicPeriodTypeQuery, AcademicPeriodTypeRepository, CreateAcademicPeriodType,
        UpdateAcademicPeriodType,
    },
    domain::activity::repository_error::RepositoryError,
    infrastructure::persistence::postgres::academic_period_type_repository::SqlxAcademicPeriodTypeRepository,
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
async fn academic_period_type_repository_supports_crud_filters_and_case_insensitive_uniqueness() {
    let pool = test_pool().await;
    let repository = SqlxAcademicPeriodTypeRepository::new(pool.clone());
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let code = format!("TYPE_{unique}");
    let name = format!("Period type {unique}");

    let created = repository
        .create(&CreateAcademicPeriodType {
            code: code.clone(),
            name: name.clone(),
        })
        .await
        .unwrap();
    assert!(created.active);

    let duplicate_code = repository
        .create(&CreateAcademicPeriodType {
            code: code.to_lowercase(),
            name: format!("Other {unique}"),
        })
        .await;
    assert_eq!(duplicate_code, Err(RepositoryError::DuplicateKey));

    let duplicate_name = repository
        .create(&CreateAcademicPeriodType {
            code: format!("OTHER_{unique}"),
            name: name.to_uppercase(),
        })
        .await;
    assert_eq!(duplicate_name, Err(RepositoryError::DuplicateKey));

    let listed = repository
        .list(&AcademicPeriodTypeQuery {
            active: Some(true),
            search: Some(unique.clone()),
            limit: 20,
            offset: 0,
        })
        .await
        .unwrap();
    assert!(
        listed
            .iter()
            .any(|period_type| period_type.id == created.id)
    );

    let updated = repository
        .update(
            created.id,
            &UpdateAcademicPeriodType {
                code: code.clone(),
                name: format!("Updated {unique}"),
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.name, format!("Updated {unique}"));

    let inactive = repository.set_active(created.id, false).await.unwrap();
    assert!(!inactive.active);
    assert_eq!(
        repository.find_by_id(created.id).await.unwrap().unwrap(),
        inactive
    );

    repository.delete(created.id).await.unwrap();
    assert!(repository.find_by_id(created.id).await.unwrap().is_none());
}
