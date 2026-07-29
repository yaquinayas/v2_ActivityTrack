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

pub enum SessionLoadResult{
    Existing(ActivitySession),
    New(ActivitySession),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PersistenceOperation{
    Insert,
    Update,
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
        request: ProcessActivityEventsRequest,
    ) -> Result<ProcessActivityEventsResponse, ApplicationError> {
        
        if request.events.is_empty(){
            return Err(ApplicationError::EmptyBatch);
        }

        let teacher_id = request.teacher_id;

        let mut response = ProcessActivityEventsResponse {
            accepted: Vec::new(),
            ignored: Vec::new(),
            rejected: Vec::new(),
        };

        for event in request.events{
            self.process_event(
                teacher_id,
                event,
                &mut response,
            )?;
        }
        
        Ok(response)
    }

    fn load_or_create_session(
        &self,
        teacher_id: Uuid,
        event: &ActivityEvent,
    ) -> Result<(SessionLoadResult, PersistenceOperation), ApplicationError>{
        
        if let Some(session) = self
            .session_repository
            .find_by_id(event.session_id)?
        {
            return Ok((
                session,
                PersistenceOperation::Update,
            ));
        }

        match &event.payload {
            ActivityEventPayload::SessionStarted => {
                Ok(
                    SessionLoadResult::new(
                        ActivitySession::new(
                            event.session_id,
                            teacher_id,
                            event.ocurred_at(),
                        ),
                        PersistenceOperation::Insert,
                    )
                )
            }

            _ => Err(ApplicationError::SessionNotFound),
        }
    }

    fn persist(
        &self,
        is_new: bool,
        session: &ActivitySession,
        event: &ActivityEvent,
    ) -> Result<(), ApplicationError>{
        
        match operation {

            PersistenceOperation::Insert => {
                self.session_repository
                    .insert(session)?;
            }

            PersistenceOperation::Update => {
                self.session_repository
                    .update(session)?;
            }
        }

        self.event_repository
            .save(event)?;

        Ok(())
    }
/* Process_event  Responsabilidad capa de aplicación:
1. Obtiene el agregado.
2. Delega la lógica de negocio al dominio (apply()).
3. Persiste el resultado.
4. Construye la respuesta.
*/
    fn process_event(
        &self,
        teacher_id: Uuid,
        event: ActivityEvent,
        response: &mut ProcessActivityeventsResponse,
    )->Result<(), ApplicationError>{
        
        let (mut session, operation) = 
            self.load_or_create_session(
                teacher_id,
                &event,
            )?;

        session.apply(event.clone())?;

        self.persist(
            operation,
            &session,
            &event,
        )?;

        response
            .accepted
            .push(event.metadata.id);

        Ok(())
    }
}