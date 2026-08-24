use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    application::academic::activity_availability_repository::{
        ActivityAvailabilityQuery, CreateActivityAvailability,
    },
    domain::academic::activity_availability::ActivityAvailability,
};

#[derive(Debug, Deserialize)]
pub struct ActivityAvailabilityListParams {
    pub activity_id: Option<Uuid>,
    pub academic_period_id: Option<Uuid>,
    pub course_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
    pub active: Option<bool>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl ActivityAvailabilityListParams {
    pub fn into_query(self) -> Result<ActivityAvailabilityQuery, String> {
        let limit = self.limit.unwrap_or(20);
        let offset = self.offset.unwrap_or(0);
        if !(1..=100).contains(&limit) {
            return Err("limit must be between 1 and 100.".to_string());
        }
        if offset < 0 {
            return Err("offset must be greater than or equal to 0.".to_string());
        }
        Ok(ActivityAvailabilityQuery {
            activity_id: self.activity_id,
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
pub struct CreateActivityAvailabilityDto {
    pub activity_id: Uuid,
    pub academic_period_id: Uuid,
    pub group_id: Uuid,
}

impl From<CreateActivityAvailabilityDto> for CreateActivityAvailability {
    fn from(dto: CreateActivityAvailabilityDto) -> Self {
        Self {
            activity_id: dto.activity_id,
            academic_period_id: dto.academic_period_id,
            group_id: dto.group_id,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityAvailabilityStatusDto {
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct ActivityAvailabilityDto {
    pub id: Uuid,
    pub activity_id: Uuid,
    pub academic_period_id: Uuid,
    pub group_id: Uuid,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ActivityAvailability> for ActivityAvailabilityDto {
    fn from(value: ActivityAvailability) -> Self {
        Self {
            id: value.id,
            activity_id: value.activity_id,
            academic_period_id: value.academic_period_id,
            group_id: value.group_id,
            active: value.active,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}
