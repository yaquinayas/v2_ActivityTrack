pub mod academic_period_repository;
pub mod academic_period_type_repository;
pub mod activity_catalog_entry_repository;
pub mod activity_availability_repository;
pub mod activity_category_repository;
pub mod activity_definition_repository;
pub mod activity_event_mapper;
pub mod activity_event_repository;
pub mod activity_session_mapper;
pub mod activity_session_query_repository;
pub mod activity_session_repository;
pub mod activity_suggestion_repository;
pub mod course_repository;
pub mod group_repository;
pub mod models;
pub mod onboarding_repository;
pub mod pedagogical_model_repository;
pub mod persistence_service;
pub mod teacher_repository;
pub mod teaching_context_repository;

#[cfg(test)]
pub mod integration_test;

#[cfg(test)]
mod academic_period_repository_test;

#[cfg(test)]
mod academic_period_type_repository_test;

#[cfg(test)]
mod course_repository_test;

#[cfg(test)]
mod group_repository_test;

#[cfg(test)]
mod activity_session_query_repository_test;

#[cfg(test)]
mod activity_catalog_entry_repository_test;
#[cfg(test)]
mod activity_availability_repository_test;
#[cfg(test)]
mod activity_category_repository_test;
#[cfg(test)]
mod activity_definition_repository_test;

#[cfg(test)]
mod activity_suggestion_repository_test;

#[cfg(test)]
mod onboarding_repository_test;
#[cfg(test)]
mod pedagogical_model_repository_test;

#[cfg(test)]
mod teaching_context_repository_test;
