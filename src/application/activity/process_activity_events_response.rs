use uuid::Uuid;

pub struct ProcessActivityEventsResponse {
    pub accepted: Vec<Uuid>,
    pub ignored: Vec<Uuid>,
    pub rejected: Vec<RejectedActivityEvent>,
}

pub struct RejectedActivityEvent {
    pub event_id: Uuid,
    pub reason: String,
}