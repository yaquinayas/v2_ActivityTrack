use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    application::activity::activity_definition_repository::{
        ActivityDefinitionQuery, ContextualActivityDefinition, ContextualActivityDefinitionQuery,
        CreateClassifiedActivityDefinition, UpdateActivityDefinition,
    },
    domain::activity::activity_definition::ActivityDefinition,
};

const DEFAULT_LIMIT: i64 = 20;
const MAX_LIMIT: i64 = 100;
const MAX_CODE_LENGTH: usize = 100;
const MAX_NAME_LENGTH: usize = 255;

#[derive(Debug, Deserialize)]
pub struct ActivityDefinitionListParams {
    pub teaching_context_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub active: Option<bool>,
    pub search: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl ActivityDefinitionListParams {
    pub fn into_query(self, force_active: bool) -> Result<ActivityDefinitionQuery, String> {
        let limit = self.limit.unwrap_or(DEFAULT_LIMIT);
        let offset = self.offset.unwrap_or(0);

        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(format!("limit must be between 1 and {MAX_LIMIT}."));
        }
        if offset < 0 {
            return Err("offset must be greater than or equal to 0.".to_string());
        }

        let search = self
            .search
            .map(|search| search.trim().to_string())
            .filter(|search| !search.is_empty());

        Ok(ActivityDefinitionQuery {
            active: if force_active {
                Some(true)
            } else {
                self.active
            },
            search,
            limit,
            offset,
        })
    }

    pub fn into_contextual_query(
        self,
        teaching_context_id: Uuid,
    ) -> Result<ContextualActivityDefinitionQuery, String> {
        let limit = self.limit.unwrap_or(DEFAULT_LIMIT);
        let offset = self.offset.unwrap_or(0);
        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(format!("limit must be between 1 and {MAX_LIMIT}."));
        }
        if offset < 0 {
            return Err("offset must be greater than or equal to 0.".to_string());
        }
        Ok(ContextualActivityDefinitionQuery {
            teaching_context_id,
            category_id: self.category_id,
            search: self
                .search
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty()),
            limit,
            offset,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateActivityDefinitionDto {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Uuid,
}

impl CreateActivityDefinitionDto {
    pub fn into_command(self) -> Result<CreateClassifiedActivityDefinition, String> {
        let (code, name, description) = validate_fields(self.code, self.name, self.description)?;
        Ok(CreateClassifiedActivityDefinition {
            code,
            name,
            description,
            category_id: self.category_id,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateActivityDefinitionDto {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

impl UpdateActivityDefinitionDto {
    pub fn into_command(self) -> Result<UpdateActivityDefinition, String> {
        let (code, name, description) = validate_fields(self.code, self.name, self.description)?;
        Ok(UpdateActivityDefinition {
            code,
            name,
            description,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityDefinitionStatusDto {
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct ActivityDefinitionDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ActivityDefinition> for ActivityDefinitionDto {
    fn from(definition: ActivityDefinition) -> Self {
        Self {
            id: definition.id,
            code: definition.code,
            name: definition.name,
            description: definition.description,
            active: definition.active,
            created_at: definition.created_at,
            updated_at: definition.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ContextualActivityDefinitionDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub model: ContextualActivityModelDto,
    pub category: ContextualActivityCategoryDto,
}

#[derive(Debug, Serialize)]
pub struct ContextualActivityModelDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct ContextualActivityCategoryDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub sort_order: i32,
}

#[derive(Debug, Serialize)]
pub struct ContextualActivityDefinitionListDto {
    pub items: Vec<ContextualActivityDefinitionDto>,
    pub limit: i64,
    pub offset: i64,
}

impl From<ContextualActivityDefinition> for ContextualActivityDefinitionDto {
    fn from(value: ContextualActivityDefinition) -> Self {
        Self {
            id: value.definition.id,
            code: value.definition.code,
            name: value.definition.name,
            description: value.definition.description,
            active: value.definition.active,
            created_at: value.definition.created_at,
            updated_at: value.definition.updated_at,
            model: ContextualActivityModelDto {
                id: value.model.id,
                code: value.model.code,
                name: value.model.name,
            },
            category: ContextualActivityCategoryDto {
                id: value.category.id,
                code: value.category.code,
                name: value.category.name,
                sort_order: value.category.sort_order,
            },
        }
    }
}

fn validate_fields(
    code: String,
    name: String,
    description: Option<String>,
) -> Result<(String, String, Option<String>), String> {
    let code = code.trim().to_string();
    let name = name.trim().to_string();

    if code.is_empty() || code.chars().count() > MAX_CODE_LENGTH {
        return Err(format!(
            "code must contain between 1 and {MAX_CODE_LENGTH} characters."
        ));
    }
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
    if name.is_empty() || name.chars().count() > MAX_NAME_LENGTH {
        return Err(format!(
            "name must contain between 1 and {MAX_NAME_LENGTH} characters."
        ));
    }

    let description = description
        .map(|description| description.trim().to_string())
        .filter(|description| !description.is_empty());

    Ok((code, name, description))
}
