use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    application::onboarding_repository::OnboardingRepository,
    domain::{
        activity::repository_error::RepositoryError,
        onboarding::{OnboardingStatus, TeacherOnboarding},
    },
};

#[derive(sqlx::FromRow)]
struct TeacherOnboardingRow {
    teacher_id: Uuid,
    initial_survey_status: String,
    completed_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TryFrom<TeacherOnboardingRow> for TeacherOnboarding {
    type Error = RepositoryError;

    fn try_from(row: TeacherOnboardingRow) -> Result<Self, Self::Error> {
        let status = OnboardingStatus::try_from(row.initial_survey_status.as_str())
            .map_err(RepositoryError::MappingError)?;

        if status == OnboardingStatus::Completed && row.completed_at.is_none() {
            return Err(RepositoryError::MappingError(
                "Completed onboarding must have completed_at.".to_string(),
            ));
        }

        Ok(Self {
            teacher_id: row.teacher_id,
            status,
            completed_at: row.completed_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

pub struct SqlxOnboardingRepository {
    pool: PgPool,
}

impl SqlxOnboardingRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

const RETURNING_COLUMNS: &str = r#"
    teacher_id, initial_survey_status, completed_at, created_at, updated_at
"#;

#[async_trait]
impl OnboardingRepository for SqlxOnboardingRepository {
    async fn get_or_create(&self, teacher_id: Uuid) -> Result<TeacherOnboarding, RepositoryError> {
        let sql = format!(
            r#"
            INSERT INTO teacher_onboarding (teacher_id)
            VALUES ($1)
            ON CONFLICT (teacher_id) DO UPDATE
            SET teacher_id = EXCLUDED.teacher_id
            RETURNING {RETURNING_COLUMNS}
            "#
        );
        let row = sqlx::query_as::<_, TeacherOnboardingRow>(&sql)
            .bind(teacher_id)
            .fetch_one(&self.pool)
            .await?;

        row.try_into()
    }

    async fn complete(&self, teacher_id: Uuid) -> Result<TeacherOnboarding, RepositoryError> {
        let sql = format!(
            r#"
            INSERT INTO teacher_onboarding
                (teacher_id, initial_survey_status, completed_at)
            VALUES ($1, 'Completed', NOW())
            ON CONFLICT (teacher_id) DO UPDATE
            SET initial_survey_status = 'Completed',
                completed_at = COALESCE(teacher_onboarding.completed_at, NOW()),
                updated_at = CASE
                    WHEN teacher_onboarding.initial_survey_status = 'Completed'
                        THEN teacher_onboarding.updated_at
                    ELSE NOW()
                END
            RETURNING {RETURNING_COLUMNS}
            "#
        );
        let row = sqlx::query_as::<_, TeacherOnboardingRow>(&sql)
            .bind(teacher_id)
            .fetch_one(&self.pool)
            .await?;

        row.try_into()
    }
}
