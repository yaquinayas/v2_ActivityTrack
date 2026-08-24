use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    application::academic::teaching_context_repository::{
        CreateTeachingContext, TeachingContextQuery,
    },
    domain::academic::teaching_context::TeachingContext,
};

const DEFAULT_LIMIT: i64 = 20;
const MAX_LIMIT: i64 = 100;

#[derive(Debug, Deserialize)]
pub struct TeachingContextListParams {
    pub teacher_id: Option<Uuid>,
    pub academic_period_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
    pub active: Option<bool>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl TeachingContextListParams {
    pub fn into_query(self) -> Result<TeachingContextQuery, String> {
        let limit = self.limit.unwrap_or(DEFAULT_LIMIT);
        let offset = self.offset.unwrap_or(0);
        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(format!("limit must be between 1 and {MAX_LIMIT}."));
        }
        if offset < 0 {
            return Err("offset must be greater than or equal to 0.".to_string());
        }
        Ok(TeachingContextQuery {
            teacher_id: self.teacher_id,
            academic_period_id: self.academic_period_id,
            course_id: self.course_id,
            group_id: self.group_id,
            active: self.active,
            limit,
            offset,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateTeachingContextDto {
    pub teacher_id: Uuid,
    pub academic_period_id: Uuid,
    pub group_id: Uuid,
}

impl From<CreateTeachingContextDto> for CreateTeachingContext {
    fn from(dto: CreateTeachingContextDto) -> Self {
        Self {
            teacher_id: dto.teacher_id,
            academic_period_id: dto.academic_period_id,
            group_id: dto.group_id,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TeachingContextStatusDto {
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct TeachingContextDto {
    pub id: Uuid,
    pub teacher_id: Uuid,
    pub academic_period_id: Uuid,
    pub group_id: Uuid,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<TeachingContext> for TeachingContextDto {
    fn from(context: TeachingContext) -> Self {
        Self {
            id: context.id,
            teacher_id: context.teacher_id,
            academic_period_id: context.academic_period_id,
            group_id: context.group_id,
            active: context.active,
            created_at: context.created_at,
            updated_at: context.updated_at,
        }
    }
}
