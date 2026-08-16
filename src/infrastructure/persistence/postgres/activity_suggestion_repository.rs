use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::{
    application::activity_suggestion_repository::{
        ActivitySuggestionQuery, ActivitySuggestionRepository, CreateActivitySuggestion,
        ReviewActivitySuggestion, UpdateActivitySuggestion,
    },
    domain::{
        activity::repository_error::RepositoryError,
        activity_suggestion::{ActivitySuggestion, ActivitySuggestionStatus},
    },
};

#[derive(sqlx::FromRow)]
struct ActivitySuggestionRow {
    id: Uuid,
    teacher_id: Uuid,
    proposed_name: String,
    proposed_description: Option<String>,
    status: String,
    review_comment: Option<String>,
    reviewed_at: Option<DateTime<Utc>>,
    reviewed_by: Option<Uuid>,
    created_activity_definition_id: Option<Uuid>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TryFrom<ActivitySuggestionRow> for ActivitySuggestion {
    type Error = RepositoryError;

    fn try_from(row: ActivitySuggestionRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            teacher_id: row.teacher_id,
            proposed_name: row.proposed_name,
            proposed_description: row.proposed_description,
            status: ActivitySuggestionStatus::try_from(row.status.as_str())
                .map_err(RepositoryError::MappingError)?,
            review_comment: row.review_comment,
            reviewed_at: row.reviewed_at,
            reviewed_by: row.reviewed_by,
            created_activity_definition_id: row.created_activity_definition_id,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

pub struct SqlxActivitySuggestionRepository {
    pool: PgPool,
}

impl SqlxActivitySuggestionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

const COLUMNS: &str = r#"
    id, teacher_id, proposed_name, proposed_description, status,
    review_comment, reviewed_at, reviewed_by,
    created_activity_definition_id, created_at, updated_at
"#;

fn write_error(error: sqlx::Error) -> RepositoryError {
    match &error {
        sqlx::Error::Database(database_error)
            if database_error.code().as_deref() == Some("23505") =>
        {
            RepositoryError::DuplicateKey
        }
        sqlx::Error::Database(database_error)
            if database_error.code().as_deref() == Some("23503") =>
        {
            RepositoryError::EntityInUse
        }
        _ => RepositoryError::DatabaseError(error.to_string()),
    }
}

async fn locked_suggestion(
    transaction: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<ActivitySuggestionRow, RepositoryError> {
    let sql = format!("SELECT {COLUMNS} FROM activity_suggestions WHERE id = $1 FOR UPDATE");
    sqlx::query_as::<_, ActivitySuggestionRow>(&sql)
        .bind(id)
        .fetch_optional(&mut **transaction)
        .await?
        .ok_or(RepositoryError::NotFound)
}

#[async_trait]
impl ActivitySuggestionRepository for SqlxActivitySuggestionRepository {
    async fn create(
        &self,
        command: &CreateActivitySuggestion,
    ) -> Result<ActivitySuggestion, RepositoryError> {
        let sql = format!(
            r#"
            INSERT INTO activity_suggestions
                (teacher_id, proposed_name, proposed_description)
            VALUES ($1, $2, $3)
            RETURNING {COLUMNS}
            "#
        );
        sqlx::query_as::<_, ActivitySuggestionRow>(&sql)
            .bind(command.teacher_id)
            .bind(&command.proposed_name)
            .bind(&command.proposed_description)
            .fetch_one(&self.pool)
            .await
            .map_err(write_error)?
            .try_into()
    }

    async fn list(
        &self,
        query: &ActivitySuggestionQuery,
    ) -> Result<Vec<ActivitySuggestion>, RepositoryError> {
        let sql = format!(
            r#"
            SELECT {COLUMNS}
            FROM activity_suggestions
            WHERE ($1::uuid IS NULL OR teacher_id = $1)
              AND ($2::text IS NULL OR status = $2)
              AND ($3::timestamptz IS NULL OR created_at >= $3)
              AND ($4::timestamptz IS NULL OR created_at <= $4)
            ORDER BY created_at DESC, id DESC
            LIMIT $5 OFFSET $6
            "#
        );
        let rows = sqlx::query_as::<_, ActivitySuggestionRow>(&sql)
            .bind(query.teacher_id)
            .bind(query.status.map(|status| status.to_string()))
            .bind(query.created_from)
            .bind(query.created_to)
            .bind(query.limit)
            .bind(query.offset)
            .fetch_all(&self.pool)
            .await?;

        rows.into_iter().map(ActivitySuggestion::try_from).collect()
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<ActivitySuggestion>, RepositoryError> {
        let sql = format!("SELECT {COLUMNS} FROM activity_suggestions WHERE id = $1");
        sqlx::query_as::<_, ActivitySuggestionRow>(&sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?
            .map(ActivitySuggestion::try_from)
            .transpose()
    }

    async fn update_pending(
        &self,
        id: Uuid,
        teacher_id: Uuid,
        command: &UpdateActivitySuggestion,
    ) -> Result<ActivitySuggestion, RepositoryError> {
        let sql = format!(
            r#"
            UPDATE activity_suggestions
            SET proposed_name = $3, proposed_description = $4, updated_at = NOW()
            WHERE id = $1 AND teacher_id = $2 AND status = 'Pending'
            RETURNING {COLUMNS}
            "#
        );
        sqlx::query_as::<_, ActivitySuggestionRow>(&sql)
            .bind(id)
            .bind(teacher_id)
            .bind(&command.proposed_name)
            .bind(&command.proposed_description)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(RepositoryError::ConcurrencyConflict)?
            .try_into()
    }

    async fn remove_by_teacher(&self, id: Uuid, teacher_id: Uuid) -> Result<(), RepositoryError> {
        let mut transaction = self.pool.begin().await?;
        let row = locked_suggestion(&mut transaction, id).await?;
        if row.teacher_id != teacher_id {
            return Err(RepositoryError::NotFound);
        }

        match ActivitySuggestionStatus::try_from(row.status.as_str())
            .map_err(RepositoryError::MappingError)?
        {
            ActivitySuggestionStatus::Pending => {
                sqlx::query("DELETE FROM activity_suggestions WHERE id = $1")
                    .bind(id)
                    .execute(&mut *transaction)
                    .await?;
            }
            ActivitySuggestionStatus::Approved => {
                let definition_id = row.created_activity_definition_id.ok_or_else(|| {
                    RepositoryError::MappingError(
                        "Approved suggestion must reference an activity definition.".to_string(),
                    )
                })?;
                let has_segments: bool = sqlx::query_scalar(
                    "SELECT EXISTS (SELECT 1 FROM activity_segments WHERE activity_definition_id = $1)",
                )
                .bind(definition_id)
                .fetch_one(&mut *transaction)
                .await?;
                if has_segments {
                    return Err(RepositoryError::EntityInUse);
                }

                sqlx::query(
                    r#"
                    UPDATE activity_suggestions
                    SET status = 'Cancelled', created_activity_definition_id = NULL,
                        updated_at = NOW()
                    WHERE id = $1
                    "#,
                )
                .bind(id)
                .execute(&mut *transaction)
                .await?;
                sqlx::query("DELETE FROM activity_definitions WHERE id = $1")
                    .bind(definition_id)
                    .execute(&mut *transaction)
                    .await
                    .map_err(write_error)?;
            }
            ActivitySuggestionStatus::Rejected | ActivitySuggestionStatus::Cancelled => {
                return Err(RepositoryError::ConcurrencyConflict);
            }
        }

        transaction.commit().await?;
        Ok(())
    }

    async fn review_pending(
        &self,
        id: Uuid,
        reviewed_by: Uuid,
        review: &ReviewActivitySuggestion,
    ) -> Result<ActivitySuggestion, RepositoryError> {
        let mut transaction = self.pool.begin().await?;
        let row = locked_suggestion(&mut transaction, id).await?;
        if row.status != "Pending" {
            return Err(RepositoryError::ConcurrencyConflict);
        }

        let (status, comment, definition_id) = match review {
            ReviewActivitySuggestion::Approve {
                review_comment,
                code,
                name,
                description,
            } => {
                let definition_id: Uuid = sqlx::query_scalar(
                    r#"
                    INSERT INTO activity_definitions (code, name, description)
                    VALUES ($1, $2, $3)
                    RETURNING id
                    "#,
                )
                .bind(code)
                .bind(name)
                .bind(description)
                .fetch_one(&mut *transaction)
                .await
                .map_err(write_error)?;
                ("Approved", review_comment, Some(definition_id))
            }
            ReviewActivitySuggestion::Reject { review_comment } => {
                ("Rejected", review_comment, None)
            }
        };

        let sql = format!(
            r#"
            UPDATE activity_suggestions
            SET status = $2, review_comment = $3, reviewed_at = NOW(),
                reviewed_by = $4, created_activity_definition_id = $5,
                updated_at = NOW()
            WHERE id = $1
            RETURNING {COLUMNS}
            "#
        );
        let result = sqlx::query_as::<_, ActivitySuggestionRow>(&sql)
            .bind(id)
            .bind(status)
            .bind(comment)
            .bind(reviewed_by)
            .bind(definition_id)
            .fetch_one(&mut *transaction)
            .await?
            .try_into()?;
        transaction.commit().await?;

        Ok(result)
    }
}
