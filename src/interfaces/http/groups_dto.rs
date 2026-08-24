use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    application::academic::group_repository::{CreateGroup, GroupQuery, UpdateGroup},
    domain::academic::group::Group,
};

const DEFAULT_LIMIT: i64 = 20;
const MAX_LIMIT: i64 = 100;
const MAX_CODE_LENGTH: usize = 100;
const MAX_NAME_LENGTH: usize = 255;

#[derive(Debug, Deserialize)]
pub struct GroupListParams {
    pub course_id: Uuid,
    pub active: Option<bool>,
    pub search: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl GroupListParams {
    pub fn into_query(self, force_active: bool) -> Result<GroupQuery, String> {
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
        Ok(GroupQuery {
            course_id: self.course_id,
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
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateGroupDto {
    pub course_id: Uuid,
    pub code: String,
    pub name: String,
}

impl CreateGroupDto {
    pub fn into_command(self) -> Result<CreateGroup, String> {
        let (code, name) = validate_fields(self.code, self.name)?;
        Ok(CreateGroup {
            course_id: self.course_id,
            code,
            name,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateGroupDto {
    pub code: String,
    pub name: String,
}

impl UpdateGroupDto {
    pub fn into_command(self) -> Result<UpdateGroup, String> {
        let (code, name) = validate_fields(self.code, self.name)?;
        Ok(UpdateGroup { code, name })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroupStatusDto {
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct GroupDto {
    pub id: Uuid,
    pub course_id: Uuid,
    pub code: String,
    pub name: String,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Group> for GroupDto {
    fn from(group: Group) -> Self {
        Self {
            id: group.id,
            course_id: group.course_id,
            code: group.code,
            name: group.name,
            active: group.active,
            created_at: group.created_at,
            updated_at: group.updated_at,
        }
    }
}

fn validate_fields(code: String, name: String) -> Result<(String, String), String> {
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
    Ok((code, name))
}
