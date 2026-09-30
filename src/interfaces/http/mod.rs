pub mod academic_period_types_dto;
pub mod academic_period_types_handler;
pub mod academic_periods_dto;
pub mod academic_periods_handler;
pub mod activity_availabilities_dto;
pub mod activity_availabilities_handler;
pub mod activity_catalog_entries_dto;
pub mod activity_catalog_entries_handler;
pub mod activity_categories_dto;
pub mod activity_categories_handler;
pub mod activity_definitions_dto;
pub mod activity_definitions_handler;
pub mod activity_events_dto;
pub mod activity_events_handler;
pub mod activity_sessions_dto;
pub mod activity_sessions_handler;
pub mod activity_suggestions_dto;
pub mod activity_suggestions_handler;
pub mod courses_dto;
pub mod courses_handler;
pub mod extractors;
pub mod groups_dto;
pub mod groups_handler;
pub mod http_error;
pub mod onboarding_dto;
pub mod onboarding_handler;
pub mod pedagogical_models_dto;
pub mod pedagogical_models_handler;
pub mod router;
pub mod teachers_dto;
pub mod teachers_handler;
pub mod teaching_contexts_dto;
pub mod teaching_contexts_handler;

#[cfg(test)]
mod academic_period_types_dto_test;
#[cfg(test)]
mod activity_availabilities_dto_test;
#[cfg(test)]
mod activity_categories_dto_test;

#[cfg(test)]
mod academic_periods_dto_test;

#[cfg(test)]
mod activity_definitions_dto_test;

#[cfg(test)]
mod activity_events_dto_test;

#[cfg(test)]
mod activity_sessions_dto_test;

#[cfg(test)]
mod activity_suggestions_dto_test;

#[cfg(test)]
mod courses_dto_test;

#[cfg(test)]
mod groups_dto_test;

#[cfg(test)]
mod teaching_contexts_dto_test;

#[cfg(test)]
mod teachers_dto_test;

#[cfg(test)]
mod onboarding_dto_test;
#[cfg(test)]
mod pedagogical_models_dto_test;

#[cfg(test)]
mod router_test;
