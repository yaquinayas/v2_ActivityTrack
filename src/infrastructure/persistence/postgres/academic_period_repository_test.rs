use chrono::NaiveDate;
use sqlx::{PgPool, postgres::PgPoolOptions};
use uuid::Uuid;

use crate::{
    application::academic::{
        academic_period_repository::{
            AcademicPeriodQuery, AcademicPeriodRepository, CreateAcademicPeriod,
            UpdateAcademicPeriod,
        },
        academic_period_type_repository::{AcademicPeriodTypeRepository, CreateAcademicPeriodType},
    },
    domain::activity::repository_error::RepositoryError,
    infrastructure::persistence::postgres::{
        academic_period_repository::SqlxAcademicPeriodRepository,
        academic_period_type_repository::SqlxAcademicPeriodTypeRepository,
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
async fn academic_period_repository_supports_crud_filters_and_active_type_validation() {
    let pool = test_pool().await;
    let type_repository = SqlxAcademicPeriodTypeRepository::new(pool.clone());
    let repository = SqlxAcademicPeriodRepository::new(pool.clone());
    let unique = Uuid::new_v4().simple().to_string().to_uppercase();
    let period_type = type_repository
        .create(&CreateAcademicPeriodType {
            code: format!("PERIOD_TYPE_{unique}"),
            name: format!("Period type {unique}"),
        })
        .await
        .unwrap();
    let code = format!("PERIOD_{unique}");
    let start_date = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    let end_date = NaiveDate::from_ymd_opt(2026, 6, 30).unwrap();

    let created = repository
        .create(&CreateAcademicPeriod {
            code: code.clone(),
            label: format!("Academic period {unique}"),
            academic_period_type_id: period_type.id,
            start_date,
            end_date,
        })
        .await
        .unwrap();
    assert!(created.active);

    let duplicate = repository
        .create(&CreateAcademicPeriod {
            code: code.to_lowercase(),
            label: "Duplicate".to_string(),
            academic_period_type_id: period_type.id,
            start_date,
            end_date,
        })
        .await;
    assert_eq!(duplicate, Err(RepositoryError::DuplicateKey));

    let listed = repository
        .list(&AcademicPeriodQuery {
            active: Some(true),
            search: Some(unique.clone()),
            limit: 20,
            offset: 0,
        })
        .await
        .unwrap();
    assert!(listed.iter().any(|period| period.id == created.id));

    let updated = repository
        .update(
            created.id,
            &UpdateAcademicPeriod {
                code: code.clone(),
                label: format!("Updated {unique}"),
                academic_period_type_id: period_type.id,
                start_date,
                end_date,
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.label, format!("Updated {unique}"));

    let inactive = repository.set_active(created.id, false).await.unwrap();
    assert!(!inactive.active);
    type_repository
        .set_active(period_type.id, false)
        .await
        .unwrap();
    assert_eq!(
        repository.set_active(created.id, true).await,
        Err(RepositoryError::InactiveReference)
    );
    assert_eq!(
        type_repository.delete(period_type.id).await,
        Err(RepositoryError::EntityInUse)
    );

    repository.delete(created.id).await.unwrap();
    type_repository.delete(period_type.id).await.unwrap();
}
