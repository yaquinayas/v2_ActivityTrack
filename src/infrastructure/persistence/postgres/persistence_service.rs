use std::cell::RefCell;

use sqlx::{PgPool, Postgres, Transaction};

use crate::{
    application::activity::{
        errors::ApplicationError, process_activity_events_request::ProcessActivityEventsRequest,
        process_activity_events_response::ProcessActivityEventsResponse,
        process_activity_events_use_case::ProcessActivityEventsUseCase,
    },
    domain::activity::repository_error::RepositoryError,
    infrastructure::persistence::postgres::{
        activity_event_repository::SqlxActivityEventRepository,
        activity_session_repository::SqlxActivitySessionRepository,
    },
};

pub struct PersistenceService {
    pool: PgPool,
}

impl PersistenceService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn begin_transaction(&self) -> Result<Transaction<'_, Postgres>, RepositoryError> {
        Ok(self.pool.begin().await?)
    }

    pub async fn process_activity_events(
        &self,
        request: ProcessActivityEventsRequest,
    ) -> Result<ProcessActivityEventsResponse, ApplicationError> {
        let transaction = RefCell::new(self.begin_transaction().await?);

        let result = {
            let mut session_repository = SqlxActivitySessionRepository::new(&transaction);
            let mut event_repository = SqlxActivityEventRepository::new(&transaction);

            let mut use_case =
                ProcessActivityEventsUseCase::new(&mut session_repository, &mut event_repository);

            use_case.execute(request).await
        };

        let transaction = transaction.into_inner();

        match result {
            Ok(response) => {
                transaction.commit().await.map_err(RepositoryError::from)?;
                Ok(response)
            }
            Err(error) => {
                transaction
                    .rollback()
                    .await
                    .map_err(RepositoryError::from)?;
                Err(error)
            }
        }
    }
}
