use super::errors::ActivityDomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Started,
    Paused,
    Completed,
    Cancelled,
}

impl SessionState {
    pub fn pause(self) -> Result<Self, ActivityDomainError> {
        match self {
            SessionState::Started => Ok(SessionState::Paused),
            SessionState::Paused => Ok(SessionState::Paused),
            SessionState::Completed => Err(ActivityDomainError::SessionCompleted),
            SessionState::Cancelled => Err(ActivityDomainError::SessionCancelled),
        }
    }

    pub fn resume(self) -> Result<Self, ActivityDomainError> {
        match self {
            SessionState::Paused => Ok(SessionState::Started),
            SessionState::Started => Ok(SessionState::Started),
            SessionState::Completed => Err(ActivityDomainError::SessionCompleted),
            SessionState::Cancelled => Err(ActivityDomainError::SessionCancelled),
        }
    }

    pub fn complete(self) -> Result<Self, ActivityDomainError> {
        match self {
            SessionState::Started | SessionState::Paused => {
                Ok(SessionState::Completed)
            }
            SessionState::Completed => Ok(SessionState::Completed),
            SessionState::Cancelled => Err(ActivityDomainError::SessionCancelled),
        }
    }

    pub fn cancel(self) -> Result<Self, ActivityDomainError> {
        match self {
            SessionState::Completed => Err(ActivityDomainError::SessionCompleted),
            SessionState::Cancelled => Ok(SessionState::Cancelled),
            SessionState::Started | SessionState::Paused => {
                Ok(SessionState::Cancelled)
            }
        }
    }

    pub fn is_active(self) -> bool {
        matches!(self, SessionState::Started)
    }

    pub fn is_paused(self) -> bool {
        matches!(self, SessionState::Paused)
    }

    pub fn is_completed(self) -> bool {
        matches!(self, SessionState::Completed)
    }

    pub fn is_cancelled(self) -> bool {
        matches!(self, SessionState::Cancelled)
    }

    pub fn is_closed(self) -> bool {
        matches!(self, SessionState::Completed | SessionState::Cancelled)
    }
}