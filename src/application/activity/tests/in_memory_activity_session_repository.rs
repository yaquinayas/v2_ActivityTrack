use async_trait::async_trait;

use std::{collections::HashMap, sync::Mutex};

use uuid::Uuid;

use crate::application::activity::{
    activity_event_repository::ActivityEventRepository,
    activity_session_repository::ActivitySessionRepository,
};
use crate::domain::activity::{
    activity_session::ActivitySession, repository_error::RepositoryError,
};

pub struct InMemoryActivitySessionRepository {
    sessions: Mutex<HashMap<Uuid, ActivitySession>>,
}
//constructor
impl InMemoryActivitySessionRepository {
    pub fn new() -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
        }
    }
    pub fn len(&self) -> usize {
        self.sessions.lock().unwrap().len()
    }

    pub fn get(&self, id: Uuid) -> Option<ActivitySession> {
        self.sessions.lock().unwrap().get(&id).cloned()
    }
}
//impl trait
#[async_trait]
impl ActivitySessionRepository for InMemoryActivitySessionRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<ActivitySession>, RepositoryError> {
        Ok(self.sessions.lock().unwrap().get(&id).cloned())
    }

    async fn insert(&mut self, session: &ActivitySession) -> Result<(), RepositoryError> {
        self.sessions
            .lock()
            .unwrap()
            .insert(session.id, session.clone());

        Ok(())
    }

    async fn update(&mut self, session: &ActivitySession) -> Result<(), RepositoryError> {
        self.sessions
            .lock()
            .unwrap()
            .insert(session.id, session.clone());

        Ok(())
    }
}
