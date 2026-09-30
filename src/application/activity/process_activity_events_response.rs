use uuid::Uuid;

#[derive(Debug)]
pub struct ProcessActivityEventsResponse {
    pub accepted: Vec<Uuid>,
    pub ignored: Vec<Uuid>,
    pub rejected: Vec<RejectedActivityEvent>,
}

#[derive(Debug)]
pub struct RejectedActivityEvent {
    pub event_id: Uuid,
    pub reason: String,
}
