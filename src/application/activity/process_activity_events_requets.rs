use crate::domain::activity::activity_event::ActivityEvent;

pub struct ProcessActivityEventsRequest {
    pub events: Vec<ActivityEvent>,
}