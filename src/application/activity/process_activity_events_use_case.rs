use uuid::Uuid;

use crate::domain::activity::{
    activity_event::{
        ActivityEvent,
        ActivityEventPayload,
    },
    activity_session::ActivitySession,
};

use super::{
    activity_event_repository::ActivityEventRepository,
    activity_session_repository::ActivitySessionRepository,
    errors::ApplicationError,
    process_activity_events_request::ProcessActivityEventsRequest,
    process_activity_events_response::ProcessActivityEventsResponse,
};


pub struct ProcessActivityEventsUseCase<
    'a,
    S: ActivitySessionRepository,
    E: ActivityEventRepository,
> where
    S: ActivitySessionRepository,
    E: ActivityEventRepository,
{
    session_repository: &'a mut S,
    event_repository: &'a mut E,
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PersistenceOperation{
    Insert,
    Update,
}

impl<'a, S, E> ProcessActivityEventsUseCase<'a, S, E>
where
    S: ActivitySessionRepository,
    E: ActivityEventRepository,
{

    pub fn new(
        session_repository: &'a mut S,
        event_repository: &'a mut E,
    ) -> Self {
        Self {
            session_repository,
            event_repository,
        }
    }

    pub async fn execute(
        &mut self,
        request: ProcessActivityEventsRequest,
    ) -> Result<ProcessActivityEventsResponse, ApplicationError> {
        
        if request.events.is_empty(){
            return Err(ApplicationError::EmptyBatch);
        }

        let teacher_id = request.teacher_id;

        let mut events = request.events;

        Self::sort_events_in_place(&mut events);
        
        let grouped_events = Self::group_events_by_session(events);

        let mut response = ProcessActivityEventsResponse {
            accepted: Vec::new(),
            ignored: Vec::new(),
            rejected: Vec::new(),
        };

        for (_, session_events) in grouped_events{

            let session_events = self.filter_new_events(
                session_events,
                &mut response,
            ).await?;

            if session_events.is_empty(){
                continue;
            }

            self.process_session_events(
                teacher_id,
                session_events,
                &mut response,
            ).await?;
        }
        
        Ok(response)
    }

    async fn load_or_create_session(
        &mut self,
        teacher_id: Uuid,
        event: &ActivityEvent,
    ) -> Result<(ActivitySession, PersistenceOperation), ApplicationError>{
        
        if let Some(session) = self
            .session_repository
            .find_by_id(event.session_id)
            .await?
        {
            return Ok((
                session,
                PersistenceOperation::Update,
            ));
        }

        match &event.payload {
            ActivityEventPayload::SessionStarted => {
                Ok((
                    ActivitySession::new(
                            event.session_id,
                            teacher_id,
                            event.occurred_at(),
                        ),
                        PersistenceOperation::Insert,
                    ))
            }

            _ => Err(ApplicationError::SessionNotFound),
        }
    }

    async fn persist(
        &mut self,
        operation: PersistenceOperation,
        session: &ActivitySession,
        events: &[ActivityEvent],
    ) -> Result<(), ApplicationError>{
        
        match operation {

            PersistenceOperation::Insert => {
                self.session_repository
                    .insert(session)
                    .await?;
            }

            PersistenceOperation::Update => {
                self.session_repository
                    .update(session)
                    .await?;
            }
        }

        for event in events {
            self.event_repository
                .save(event).await?;
        }

        Ok(())
    }

    fn group_events_by_session(
        events: Vec<ActivityEvent>,
    ) -> Vec<(Uuid, Vec<ActivityEvent>)>{
        let mut groups: Vec<(Uuid, Vec<ActivityEvent>)> = Vec::new();

        for event in events {

            if let Some((_, session_events)) = groups
                .iter_mut()
                .find(|(session_id, _)| *session_id == event.session_id)
            {
                session_events.push(event);
            } else {
                groups.push((
                    event.session_id,
                    vec![event],
                ));
            }
        }

        groups
    }

    async fn process_session_events(
        &mut self,
        teacher_id: Uuid,
        events: Vec<ActivityEvent>,
        response: &mut ProcessActivityEventsResponse,
    ) -> Result<(), ApplicationError>{
        //cargar sesión
        let first_event = events
            .first()
            .ok_or(ApplicationError::EmptyBatch)?;

        let (mut session, operation) =
            self.load_or_create_session(
                teacher_id,
                first_event,
            ).await?;
        //aplicar todos los eventos
        for event in &events {
            session.apply(
                event.clone(),
            )?;
        }
        //persistir sesión
        self.persist(
            operation,
            &session,
            &events,
        ).await?;
        
        for event in &events {
            response.accepted.push(
                event.metadata.id,
            )
        }
        Ok(())
    }

    async fn filter_new_events(
        &self,
        events: Vec<ActivityEvent>,
        response: &mut ProcessActivityEventsResponse,
    ) -> Result<Vec<ActivityEvent>, ApplicationError> {

        let mut new_events = Vec::new();

        for event in events {
            if self.event_repository.exists(event.metadata.id).await? {
                response.ignored.push(
                    event.metadata.id,
                );
                continue;
            }
            new_events.push(event);
        }

        Ok(new_events)
    }


/* Process_event  Responsabilidad capa de aplicación:
1. Obtiene el agregado.
2. Delega la lógica de negocio al dominio (apply()).
3. Persiste el resultado.
4. Construye la respuesta.

No usado. Paso a procesar lotes de eventos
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
    */

    fn sort_events_in_place(
        events: &mut Vec<ActivityEvent>,
    ) {
        events.sort_by(|a, b| {
            a.occurred_at()
                .cmp(&b.occurred_at())
                .then(
                    a.metadata.sequence_number.cmp(
                        &b.metadata.sequence_number,
                    ),
                )
        });
    }

    async fn should_process(
        &self,
        event: &ActivityEvent,
    ) -> Result<bool, ApplicationError>{
        Ok(
            !self.event_repository
            .exists(event.metadata.id)
            .await?
        )
    }
}