use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    application::activity_suggestion_repository::{
        ActivitySuggestionQuery, CreateActivitySuggestion, ReviewActivitySuggestion,
        UpdateActivitySuggestion,
    },
    domain::activity_suggestion::{ActivitySuggestion, ActivitySuggestionStatus},
};

const DEFAULT_LIMIT: i64 = 20;
const MAX_LIMIT: i64 = 100;
const MAX_NAME_LENGTH: usize = 255;
const MAX_CODE_LENGTH: usize = 100;

#[derive(Debug, Deserialize)]
pub struct ActivitySuggestionListParams {
    pub status: Option<String>,
    pub teacher_id: Option<Uuid>,
    pub created_from: Option<DateTime<Utc>>,
    pub created_to: Option<DateTime<Utc>>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl ActivitySuggestionListParams {
    pub fn into_query(
        self,
        authenticated_teacher_id: Option<Uuid>,
    ) -> Result<ActivitySuggestionQuery, String> {
        let limit = self.limit.unwrap_or(DEFAULT_LIMIT);
        let offset = self.offset.unwrap_or(0);
        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(format!("limit must be between 1 and {MAX_LIMIT}."));
        }
        if offset < 0 {
            return Err("offset must be greater than or equal to 0.".to_string());
        }
        if let (Some(from), Some(to)) = (self.created_from, self.created_to)
            && from > to
        {
            return Err("created_from must be before or equal to created_to.".to_string());
        }

        Ok(ActivitySuggestionQuery {
            teacher_id: authenticated_teacher_id.or(self.teacher_id),
            status: self
                .status
                .map(|status| ActivitySuggestionStatus::try_from(status.as_str()))
                .transpose()?,
            created_from: self.created_from,
            created_to: self.created_to,
            limit,
            offset,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateActivitySuggestionDto {
    pub category_id: Uuid,
    pub teaching_context_id: Uuid,
    pub proposed_name: String,
    pub proposed_description: Option<String>,
}

impl CreateActivitySuggestionDto {
    pub fn into_command(self, teacher_id: Uuid) -> Result<CreateActivitySuggestion, String> {
        let (name, description) =
            validate_suggestion_fields(self.proposed_name, self.proposed_description)?;
        Ok(CreateActivitySuggestion {
            teacher_id,
            category_id: self.category_id,
            teaching_context_id: self.teaching_context_id,
            proposed_name: name,
            proposed_description: description,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateActivitySuggestionDto {
    pub proposed_name: String,
    pub proposed_description: Option<String>,
}

impl UpdateActivitySuggestionDto {
    pub fn into_command(self) -> Result<UpdateActivitySuggestion, String> {
        let (name, description) =
            validate_suggestion_fields(self.proposed_name, self.proposed_description)?;
        Ok(UpdateActivitySuggestion {
            proposed_name: name,
            proposed_description: description,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewActivitySuggestionDto {
    pub status: String,
    pub review_comment: String,
    pub code: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
}

impl ReviewActivitySuggestionDto {
    pub fn into_command(self) -> Result<ReviewActivitySuggestion, String> {
        let review_comment = required_text(self.review_comment, "review_comment", None)?;
        match self.status.as_str() {
            "Approved" => {
                let code = validate_code(
                    self.code
                        .ok_or_else(|| "code is required when approving.".to_string())?,
                )?;
                let name = required_text(
                    self.name
                        .ok_or_else(|| "name is required when approving.".to_string())?,
                    "name",
                    Some(MAX_NAME_LENGTH),
                )?;
                Ok(ReviewActivitySuggestion::Approve {
                    review_comment,
                    code,
                    name,
                    description: normalize_optional(self.description),
                })
            }
            "Rejected" => {
                if self.code.is_some() || self.name.is_some() || self.description.is_some() {
                    return Err(
                        "activity definition fields are not allowed when rejecting.".to_string()
                    );
                }
                Ok(ReviewActivitySuggestion::Reject { review_comment })
            }
            _ => Err("status must be Approved or Rejected.".to_string()),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ActivitySuggestionDto {
    pub id: Uuid,
    pub teacher_id: Uuid,
    pub teacher_email: Option<String>,
    pub teaching_context_id: Uuid,
    pub category: ActivitySuggestionResourceDto,
    pub model: ActivitySuggestionResourceDto,
    pub proposed_name: String,
    pub proposed_description: Option<String>,
    pub status: String,
    pub review_comment: Option<String>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub reviewed_by: Option<Uuid>,
    pub created_activity_definition_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ActivitySuggestion> for ActivitySuggestionDto {
    fn from(suggestion: ActivitySuggestion) -> Self {
        Self {
            id: suggestion.id,
            teacher_id: suggestion.teacher_id,
            teacher_email: suggestion.teacher_email,
            teaching_context_id: suggestion.teaching_context_id,
            category: ActivitySuggestionResourceDto {
                id: suggestion.category_id,
                code: suggestion.category_code,
                name: suggestion.category_name,
            },
            model: ActivitySuggestionResourceDto {
                id: suggestion.model_id,
                code: suggestion.model_code,
                name: suggestion.model_name,
            },
            proposed_name: suggestion.proposed_name,
            proposed_description: suggestion.proposed_description,
            status: suggestion.status.to_string(),
            review_comment: suggestion.review_comment,
            reviewed_at: suggestion.reviewed_at,
            reviewed_by: suggestion.reviewed_by,
            created_activity_definition_id: suggestion.created_activity_definition_id,
            created_at: suggestion.created_at,
            updated_at: suggestion.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ActivitySuggestionResourceDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

fn validate_suggestion_fields(
    name: String,
    description: Option<String>,
) -> Result<(String, Option<String>), String> {
    Ok((
        required_text(name, "proposed_name", Some(MAX_NAME_LENGTH))?,
        normalize_optional(description),
    ))
}

fn required_text(value: String, field: &str, max: Option<usize>) -> Result<String, String> {
    let value = value.trim().to_string();
    if value.is_empty() {
        return Err(format!("{field} must not be empty."));
    }
    if let Some(max) = max
        && value.chars().count() > max
    {
        return Err(format!("{field} must not exceed {max} characters."));
    }
    Ok(value)
}

fn normalize_optional(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn validate_code(code: String) -> Result<String, String> {
    let code = required_text(code, "code", Some(MAX_CODE_LENGTH))?;
    if !code.chars().all(|character| {
        character.is_ascii_uppercase()
            || character.is_ascii_digit()
            || matches!(character, '-' | '_')
    }) {
        return Err(
            "code may only contain uppercase letters, numbers, hyphens and underscores."
                .to_string(),
        );
    }
    Ok(code)
}
