use super::errors::ActivityDomainError;
use std::fmt;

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

impl fmt::Display for SessionState {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let value = match self {
            SessionState::Started => "Started",
            SessionState::Paused => "Paused",
            SessionState::Completed => "Completed",
            SessionState::Cancelled => "Cancelled",
        };
        write!(f, "{value}")
    }
}

impl TryFrom<String> for SessionState {
    type Error = ActivityDomainError;

    fn try_from(
        value: String,
    ) -> Result<Self, Self::Error> {
        SessionState::try_from(value.as_str())
    }
}

impl TryFrom<&str> for SessionState {
    type Error = ActivityDomainError;

    fn try_from(
        value: &str,
    ) -> Result<Self, Self::Error> {

        match value {

            "Started" => Ok(SessionState::Started),

            "Paused" => Ok(SessionState::Paused),

            "Completed" => Ok(SessionState::Completed),

            "Cancelled" => Ok(SessionState::Cancelled),

            _ => Err(
                ActivityDomainError::InvalidSessionState(
                    value.to_string(),
                ),
            ),
        }
    }
}
