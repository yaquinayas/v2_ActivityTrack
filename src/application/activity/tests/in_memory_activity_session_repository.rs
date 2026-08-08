use async_trait::async_trait;

use std::{
    cell::RefCell,
    collections::HashMap,
};

use uuid::Uuid;

use crate::domain::activity::{
    activity_session::ActivitySession,
    repository_error::RepositoryError,
};
use crate::application::activity::{
    activity_session_repository::ActivitySessionRepository,
    activity_event_repository::ActivityEventRepository,
};

#[derive(Clone)]
pub struct InMemoryActivitySessionRepository {
    sessions: RefCell<HashMap<Uuid, ActivitySession>>,
}
//constructor
impl InMemoryActivitySessionRepository {
    pub fn new() -> Self {
        Self {
            sessions: RefCell::new(HashMap::new()),
        }
    }
    pub fn len(&self) -> usize {

        self.sessions.borrow().len()

    }

    pub fn get(
        &self,
        id: Uuid,
    ) -> Option<ActivitySession> {

        self.sessions
            .borrow()
            .get(&id)
            .cloned()

    }
}
//impl trait
#[async_trait (?Send)]
impl ActivitySessionRepository
    for InMemoryActivitySessionRepository
{
    async fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<ActivitySession>, RepositoryError> {

        Ok(
            self.sessions
                .borrow()
                .get(&id)
                .cloned()
        )
    }

    async fn insert(
        &mut self,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError> {

        self.sessions
            .borrow_mut()
            .insert(session.id, session.clone());

        Ok(())
    }

    async fn update(
        &mut self,
        session: &ActivitySession,
    ) -> Result<(), RepositoryError> {

        self.sessions
            .borrow_mut()
            .insert(session.id, session.clone());

        Ok(())
    }

    
}