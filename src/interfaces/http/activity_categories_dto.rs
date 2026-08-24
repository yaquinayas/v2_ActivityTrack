use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    application::academic::activity_category_repository::{
        ActivityCategoryQuery, CreateActivityCategory, UpdateActivityCategory,
    },
    domain::academic::activity_category::ActivityCategory,
};

const DEFAULT_LIMIT: i64 = 20;
const MAX_LIMIT: i64 = 100;
const MAX_CODE_LENGTH: usize = 100;
const MAX_NAME_LENGTH: usize = 255;

#[derive(Debug, Deserialize)]
pub struct ActivityCategoryListParams {
    pub model_id: Uuid,
    pub active: Option<bool>,
    pub search: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl ActivityCategoryListParams {
    pub fn into_query(self, effective_only: bool) -> Result<ActivityCategoryQuery, String> {
        let limit = self.limit.unwrap_or(DEFAULT_LIMIT);
        let offset = self.offset.unwrap_or(0);
        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(format!("limit must be between 1 and {MAX_LIMIT}."));
        }
        if offset < 0 {
            return Err("offset must be greater than or equal to 0.".to_string());
        }
        Ok(ActivityCategoryQuery {
            model_id: self.model_id,
            active: if effective_only {
                Some(true)
            } else {
                self.active
            },
            search: self
                .search
                .map(|search| search.trim().to_string())
                .filter(|search| !search.is_empty()),
            effective_only,
            limit,
            offset,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateActivityCategoryDto {
    pub model_id: Uuid,
    pub code: String,
    pub name: String,
    pub sort_order: i32,
}

impl CreateActivityCategoryDto {
    pub fn into_command(self) -> Result<CreateActivityCategory, String> {
        let (code, name, sort_order) = validate_fields(self.code, self.name, self.sort_order)?;
        Ok(CreateActivityCategory {
            model_id: self.model_id,
            code,
            name,
            sort_order,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateActivityCategoryDto {
    pub code: String,
    pub name: String,
    pub sort_order: i32,
}

impl UpdateActivityCategoryDto {
    pub fn into_command(self) -> Result<UpdateActivityCategory, String> {
        let (code, name, sort_order) = validate_fields(self.code, self.name, self.sort_order)?;
        Ok(UpdateActivityCategory {
            code,
            name,
            sort_order,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityCategoryStatusDto {
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct ActivityCategoryDto {
    pub id: Uuid,
    pub model_id: Uuid,
    pub code: String,
    pub name: String,
    pub sort_order: i32,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ActivityCategory> for ActivityCategoryDto {
    fn from(category: ActivityCategory) -> Self {
        Self {
            id: category.id,
            model_id: category.model_id,
            code: category.code,
            name: category.name,
            sort_order: category.sort_order,
            active: category.active,
            created_at: category.created_at,
            updated_at: category.updated_at,
        }
    }
}

fn validate_fields(
    code: String,
    name: String,
    sort_order: i32,
) -> Result<(String, String, i32), String> {
    let code = code.trim().to_uppercase();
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
        return Err("code may only contain letters, numbers, hyphens and underscores.".to_string());
    }
    if name.is_empty() || name.chars().count() > MAX_NAME_LENGTH {
        return Err(format!(
            "name must contain between 1 and {MAX_NAME_LENGTH} characters."
        ));
    }
    if sort_order <= 0 {
        return Err("sort_order must be greater than 0.".to_string());
    }
    Ok((code, name, sort_order))
}
