use std::{
    cell::RefCell,
    collections::HashMap,
};

use uuid::Uuid;

use crate::domain::activity::{
    activity_event::ActivityEvent,
    repository_error::RepositoryError,
};
use crate::application::activity::{
    activity_event_repository::ActivityEventRepository,
};

#[derive(Clone)]
pub struct InMemoryActivityEventRepository {
    events: RefCell<HashMap<Uuid, ActivityEvent>>,
}

impl InMemoryActivityEventRepository {
    pub fn new() -> Self {
        Self {
            events: RefCell::new(HashMap::new()),
        }
    }
    pub fn len(&self) -> usize {
        self.events.borrow().len()
    }

    pub fn get(
        &self,
        id: Uuid,
    ) -> Option<ActivityEvent> {
        self.events
            .borrow()
            .get(&id)
            .cloned()
    }
}

impl ActivityEventRepository
    for InMemoryActivityEventRepository
{
    fn exists(
        &self,
        id: Uuid,
    ) -> Result<bool, RepositoryError> {

        Ok(
            self.events
                .borrow()
                .contains_key(&id)
        )
    }

    fn save(
        &self,
        event: &ActivityEvent,
    ) -> Result<(), RepositoryError> {

        self.events
            .borrow_mut()
            .insert(
                event.metadata.id,
                event.clone(),
            );

        Ok(())
    }

}
