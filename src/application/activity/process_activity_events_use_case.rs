use super::{
    activity_event_repository::ActivityEventRepository,
    activity_session_repository::ActivitySessionRepository,
    errors::ApplicationError,
    process_activity_events_request::ProcessActivityEventsRequest,
    process_actitity_events_response::ProcessActivityEventsResponse,
}

pub struct ProcessActivityEventsUseCase<
    S: ActivitySessionRepository,
    E: ActivityEventRepository,
> {
    session_repository: S,
    event_repository: E,
}

impl<S, E> ProcessActivityEventsUseCase<S, E>
where
    S: ActivitySessionRepository,
    E: ActivityEventRepository,
{

    pub fn new(
        session_repository: S,
        event_repository: E,
    ) -> Self {
        Self {
            session_repository,
            event_repository,
        }
    }

    pub fn execute(
        &self,
        _request: ProcessActivityEventsRequest,
    ) -> Result<ProcessActivityEventsResponse, ApplicationError> {
        todo!()
    }
}