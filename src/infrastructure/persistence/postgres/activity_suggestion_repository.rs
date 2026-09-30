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
    teacher_email: Option<String>,
    category_id: Uuid,
    teaching_context_id: Uuid,
    category_code: String,
    category_name: String,
    model_id: Uuid,
    model_code: String,
    model_name: String,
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
            teacher_email: row.teacher_email,
            category_id: row.category_id,
            teaching_context_id: row.teaching_context_id,
            category_code: row.category_code,
            category_name: row.category_name,
            model_id: row.model_id,
            model_code: row.model_code,
            model_name: row.model_name,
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

    async fn validate_active_relations(
        &self,
        teacher_id: Uuid,
        category_id: Uuid,
        teaching_context_id: Uuid,
    ) -> Result<(), RepositoryError> {
        let states = sqlx::query_as::<_, (bool, bool, bool, bool, bool, bool, bool)>(
            r#"
            SELECT category.active, model.active, context.active, period.active,
                   group_record.active, course.active,
                   CURRENT_DATE BETWEEN period.start_date AND period.end_date
            FROM activity_categories AS category
            INNER JOIN pedagogical_models AS model ON model.id = category.model_id
            CROSS JOIN teaching_contexts AS context
            INNER JOIN academic_periods AS period ON period.id = context.academic_period_id
            INNER JOIN groups AS group_record ON group_record.id = context.group_id
            INNER JOIN courses AS course ON course.id = group_record.course_id
            WHERE category.id = $1 AND context.id = $2 AND context.teacher_id = $3
            "#,
        )
        .bind(category_id)
        .bind(teaching_context_id)
        .bind(teacher_id)
        .fetch_optional(&self.pool)
        .await?;
        match states {
            Some((true, true, true, true, true, true, true)) => Ok(()),
            Some(_) => Err(RepositoryError::InactiveReference),
            None => Err(RepositoryError::NotFound),
        }
    }
}

const COLUMNS: &str = r#"
    suggestion.id, suggestion.teacher_id, teacher.email AS teacher_email,
    suggestion.category_id,
    suggestion.teaching_context_id,
    category.code AS category_code, category.name AS category_name,
    model.id AS model_id, model.code AS model_code, model.name AS model_name,
    suggestion.proposed_name, suggestion.proposed_description, suggestion.status,
    suggestion.review_comment, suggestion.reviewed_at, suggestion.reviewed_by,
    suggestion.created_activity_definition_id, suggestion.created_at,
    suggestion.updated_at
"#;

const FROM_JOINS: &str = r#"
    FROM activity_suggestions AS suggestion
    LEFT JOIN teachers AS teacher ON teacher.id = suggestion.teacher_id
    INNER JOIN activity_categories AS category ON category.id = suggestion.category_id
    INNER JOIN pedagogical_models AS model ON model.id = category.model_id
"#;

#[derive(sqlx::FromRow)]
struct LockedSuggestionRow {
    teacher_id: Uuid,
    category_id: Uuid,
    teaching_context_id: Uuid,
    status: String,
    created_activity_definition_id: Option<Uuid>,
}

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
) -> Result<LockedSuggestionRow, RepositoryError> {
    sqlx::query_as::<_, LockedSuggestionRow>(
        r#"
        SELECT teacher_id, category_id, teaching_context_id, status,
               created_activity_definition_id
        FROM activity_suggestions WHERE id = $1 FOR UPDATE
        "#,
    )
    .bind(id)
    .fetch_optional(&mut **transaction)
    .await?
    .ok_or(RepositoryError::NotFound)
}

async fn suggestion_in_transaction(
    transaction: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<ActivitySuggestion, RepositoryError> {
    let sql = format!("SELECT {COLUMNS} {FROM_JOINS} WHERE suggestion.id = $1");
    sqlx::query_as::<_, ActivitySuggestionRow>(&sql)
        .bind(id)
        .fetch_one(&mut **transaction)
        .await?
        .try_into()
}

#[async_trait]
impl ActivitySuggestionRepository for SqlxActivitySuggestionRepository {
    async fn create(
        &self,
        command: &CreateActivitySuggestion,
    ) -> Result<ActivitySuggestion, RepositoryError> {
        self.validate_active_relations(
            command.teacher_id,
            command.category_id,
            command.teaching_context_id,
        )
        .await?;
        let id: Uuid = sqlx::query_scalar(
            r#"
            INSERT INTO activity_suggestions
                (teacher_id, category_id, teaching_context_id, proposed_name,
                 proposed_description)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id
            "#,
        )
        .bind(command.teacher_id)
        .bind(command.category_id)
        .bind(command.teaching_context_id)
        .bind(&command.proposed_name)
        .bind(&command.proposed_description)
        .fetch_one(&self.pool)
        .await
        .map_err(write_error)?;
        self.find_by_id(id).await?.ok_or(RepositoryError::NotFound)
    }

    async fn list(
        &self,
        query: &ActivitySuggestionQuery,
    ) -> Result<Vec<ActivitySuggestion>, RepositoryError> {
        let sql = format!(
            r#"
            SELECT {COLUMNS}
            {FROM_JOINS}
            WHERE ($1::uuid IS NULL OR suggestion.teacher_id = $1)
              AND ($2::text IS NULL OR suggestion.status = $2)
              AND ($3::timestamptz IS NULL OR suggestion.created_at >= $3)
              AND ($4::timestamptz IS NULL OR suggestion.created_at <= $4)
            ORDER BY suggestion.created_at DESC, suggestion.id DESC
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
        let sql = format!("SELECT {COLUMNS} {FROM_JOINS} WHERE suggestion.id = $1");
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
        let updated_id: Option<Uuid> = sqlx::query_scalar(
            r#"
            UPDATE activity_suggestions
            SET proposed_name = $3, proposed_description = $4, updated_at = NOW()
            WHERE id = $1 AND teacher_id = $2 AND status = 'Pending'
            RETURNING id
            "#,
        )
        .bind(id)
        .bind(teacher_id)
        .bind(&command.proposed_name)
        .bind(&command.proposed_description)
        .fetch_optional(&self.pool)
        .await?;
        updated_id.ok_or(RepositoryError::ConcurrencyConflict)?;
        self.find_by_id(id).await?.ok_or(RepositoryError::NotFound)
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
                sqlx::query("DELETE FROM activity_catalog_entries WHERE activity_id = $1")
                    .bind(definition_id)
                    .execute(&mut *transaction)
                    .await?;
                sqlx::query("DELETE FROM activity_availabilities WHERE activity_id = $1")
                    .bind(definition_id)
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
                let relation = sqlx::query_as::<
                    _,
                    (Uuid, Uuid, Uuid, bool, bool, bool, bool, bool, bool, bool),
                >(
                    r#"
                    SELECT category.model_id, context.academic_period_id, context.group_id,
                           category.active, model.active, context.active, period.active,
                           group_record.active, course.active,
                           CURRENT_DATE BETWEEN period.start_date AND period.end_date
                    FROM activity_categories AS category
                    INNER JOIN pedagogical_models AS model ON model.id = category.model_id
                    CROSS JOIN teaching_contexts AS context
                    INNER JOIN academic_periods AS period
                        ON period.id = context.academic_period_id
                    INNER JOIN groups AS group_record ON group_record.id = context.group_id
                    INNER JOIN courses AS course ON course.id = group_record.course_id
                    WHERE category.id = $1 AND context.id = $2
                      AND context.teacher_id = $3
                    "#,
                )
                .bind(row.category_id)
                .bind(row.teaching_context_id)
                .bind(row.teacher_id)
                .fetch_optional(&mut *transaction)
                .await?
                .ok_or(RepositoryError::NotFound)?;
                if !(relation.3
                    && relation.4
                    && relation.5
                    && relation.6
                    && relation.7
                    && relation.8
                    && relation.9)
                {
                    return Err(RepositoryError::InactiveReference);
                }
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
                sqlx::query(
                    r#"
                    INSERT INTO activity_catalog_entries (activity_id, model_id, category_id)
                    VALUES ($1, $2, $3)
                    "#,
                )
                .bind(definition_id)
                .bind(relation.0)
                .bind(row.category_id)
                .execute(&mut *transaction)
                .await
                .map_err(write_error)?;
                sqlx::query(
                    r#"
                    INSERT INTO activity_availabilities
                        (activity_id, academic_period_id, group_id)
                    VALUES ($1, $2, $3)
                    "#,
                )
                .bind(definition_id)
                .bind(relation.1)
                .bind(relation.2)
                .execute(&mut *transaction)
                .await
                .map_err(write_error)?;
                ("Approved", review_comment, Some(definition_id))
            }
            ReviewActivitySuggestion::Reject { review_comment } => {
                ("Rejected", review_comment, None)
            }
        };

        sqlx::query(
            r#"
            UPDATE activity_suggestions
            SET status = $2, review_comment = $3, reviewed_at = NOW(),
                reviewed_by = $4, created_activity_definition_id = $5,
                updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(id)
        .bind(status)
        .bind(comment)
        .bind(reviewed_by)
        .bind(definition_id)
        .execute(&mut *transaction)
        .await?;
        let result = suggestion_in_transaction(&mut transaction, id).await?;
        transaction.commit().await?;

        Ok(result)
    }
}
