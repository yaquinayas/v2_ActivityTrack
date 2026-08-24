use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::application::academic::activity_catalog_entry_repository::{
    ActivityCatalogEntryDetail, ActivityCatalogEntryQuery, CreateActivityCatalogEntry,
};

#[derive(Debug, Deserialize)]
pub struct ActivityCatalogEntryListParams {
    pub activity_id: Option<Uuid>,
    pub model_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub active: Option<bool>,
    pub search: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl ActivityCatalogEntryListParams {
    pub fn into_query(self, effective_only: bool) -> Result<ActivityCatalogEntryQuery, String> {
        let limit = self.limit.unwrap_or(20);
        let offset = self.offset.unwrap_or(0);
        if !(1..=100).contains(&limit) {
            return Err("limit must be between 1 and 100.".to_string());
        }
        if offset < 0 {
            return Err("offset must be greater than or equal to 0.".to_string());
        }
        Ok(ActivityCatalogEntryQuery {
            activity_id: self.activity_id,
            model_id: self.model_id,
            category_id: self.category_id,
            active: if effective_only {
                Some(true)
            } else {
                self.active
            },
            search: self
                .search
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty()),
            effective_only,
            limit,
            offset,
        })
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateActivityCatalogEntryDto {
    pub activity_id: Uuid,
    pub model_id: Uuid,
    pub category_id: Uuid,
}

impl From<CreateActivityCatalogEntryDto> for CreateActivityCatalogEntry {
    fn from(dto: CreateActivityCatalogEntryDto) -> Self {
        Self {
            activity_id: dto.activity_id,
            model_id: dto.model_id,
            category_id: dto.category_id,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityCatalogEntryStatusDto {
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct ActivityCatalogEntryDto {
    pub id: Uuid,
    pub activity: CatalogResourceDto,
    pub model: CatalogResourceDto,
    pub category: CatalogCategoryDto,
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct CatalogResourceDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct CatalogCategoryDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub sort_order: i32,
}

impl From<ActivityCatalogEntryDetail> for ActivityCatalogEntryDto {
    fn from(detail: ActivityCatalogEntryDetail) -> Self {
        Self {
            id: detail.entry.id,
            activity: CatalogResourceDto {
                id: detail.activity.id,
                code: detail.activity.code,
                name: detail.activity.name,
            },
            model: CatalogResourceDto {
                id: detail.model.id,
                code: detail.model.code,
                name: detail.model.name,
            },
            category: CatalogCategoryDto {
                id: detail.category.id,
                code: detail.category.code,
                name: detail.category.name,
                sort_order: detail.category.sort_order,
            },
            active: detail.entry.active,
        }
    }
}
