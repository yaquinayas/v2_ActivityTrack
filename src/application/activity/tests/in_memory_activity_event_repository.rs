use async_trait::async_trait;
use std::{collections::HashMap, sync::Mutex};
use uuid::Uuid;

use crate::application::activity::activity_event_repository::ActivityEventRepository;
use crate::domain::activity::{activity_event::ActivityEvent, repository_error::RepositoryError};

pub struct InMemoryActivityEventRepository {
    events: Mutex<HashMap<Uuid, ActivityEvent>>,
}

impl InMemoryActivityEventRepository {
    pub fn new() -> Self {
        Self {
            events: Mutex::new(HashMap::new()),
        }
    }
    pub fn len(&self) -> usize {
        self.events.lock().unwrap().len()
    }

    pub fn get(&self, id: Uuid) -> Option<ActivityEvent> {
        self.events.lock().unwrap().get(&id).cloned()
    }
}
#[async_trait]
impl ActivityEventRepository for InMemoryActivityEventRepository {
    async fn exists(&self, id: Uuid) -> Result<bool, RepositoryError> {
        Ok(self.events.lock().unwrap().contains_key(&id))
    }

    async fn save(&self, event: &ActivityEvent) -> Result<(), RepositoryError> {
        self.events
            .lock()
            .unwrap()
            .insert(event.metadata.id, event.clone());

        Ok(())
    }
}
