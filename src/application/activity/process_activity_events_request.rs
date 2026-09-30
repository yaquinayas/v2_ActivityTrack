use crate::domain::activity::activity_event::ActivityEvent;
use uuid::Uuid;

pub struct ProcessActivityEventsRequest {
    pub teacher_id: Uuid,
    pub events: Vec<ActivityEvent>,
}
