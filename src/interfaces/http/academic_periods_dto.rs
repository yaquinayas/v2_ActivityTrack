use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    application::academic::academic_period_repository::{
        AcademicPeriodQuery, CreateAcademicPeriod, UpdateAcademicPeriod,
    },
    domain::academic::academic_period::AcademicPeriod,
};

const DEFAULT_LIMIT: i64 = 20;
const MAX_LIMIT: i64 = 100;
const MAX_CODE_LENGTH: usize = 100;
const MAX_LABEL_LENGTH: usize = 255;

#[derive(Debug, Deserialize)]
pub struct AcademicPeriodListParams {
    pub active: Option<bool>,
    pub search: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl AcademicPeriodListParams {
    pub fn into_query(self, force_active: bool) -> Result<AcademicPeriodQuery, String> {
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

        Ok(AcademicPeriodQuery {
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
pub struct CreateAcademicPeriodDto {
    pub code: String,
    pub label: String,
    pub academic_period_type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

impl CreateAcademicPeriodDto {
    pub fn into_command(self) -> Result<CreateAcademicPeriod, String> {
        let (code, label, start_date, end_date) =
            validate_fields(self.code, self.label, self.start_date, self.end_date)?;
        Ok(CreateAcademicPeriod {
            code,
            label,
            academic_period_type_id: self.academic_period_type_id,
            start_date,
            end_date,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateAcademicPeriodDto {
    pub code: String,
    pub label: String,
    pub academic_period_type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
}

impl UpdateAcademicPeriodDto {
    pub fn into_command(self) -> Result<UpdateAcademicPeriod, String> {
        let (code, label, start_date, end_date) =
            validate_fields(self.code, self.label, self.start_date, self.end_date)?;
        Ok(UpdateAcademicPeriod {
            code,
            label,
            academic_period_type_id: self.academic_period_type_id,
            start_date,
            end_date,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcademicPeriodStatusDto {
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct AcademicPeriodDto {
    pub id: Uuid,
    pub code: String,
    pub label: String,
    pub academic_period_type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<AcademicPeriod> for AcademicPeriodDto {
    fn from(period: AcademicPeriod) -> Self {
        Self {
            id: period.id,
            code: period.code,
            label: period.label,
            academic_period_type_id: period.academic_period_type_id,
            start_date: period.start_date,
            end_date: period.end_date,
            active: period.active,
            created_at: period.created_at,
            updated_at: period.updated_at,
        }
    }
}

fn validate_fields(
    code: String,
    label: String,
    start_date: NaiveDate,
    end_date: NaiveDate,
) -> Result<(String, String, NaiveDate, NaiveDate), String> {
    let code = code.trim().to_uppercase();
    let label = label.trim().to_string();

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
    if label.is_empty() || label.chars().count() > MAX_LABEL_LENGTH {
        return Err(format!(
            "label must contain between 1 and {MAX_LABEL_LENGTH} characters."
        ));
    }
    if start_date > end_date {
        return Err("start_date must be before or equal to end_date.".to_string());
    }

    Ok((code, label, start_date, end_date))
}
