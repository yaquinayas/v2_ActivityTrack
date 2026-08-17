use std::fmt;

use super::errors::ActivityDomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureMode {
    Live,
    Retrospective,
}

impl Default for CaptureMode {
    fn default() -> Self {
        Self::Live
    }
}

impl fmt::Display for CaptureMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Live => write!(formatter, "LIVE"),
            Self::Retrospective => write!(formatter, "RETROSPECTIVE"),
        }
    }
}

impl TryFrom<&str> for CaptureMode {
    type Error = ActivityDomainError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "LIVE" => Ok(Self::Live),
            "RETROSPECTIVE" => Ok(Self::Retrospective),
            value => Err(ActivityDomainError::InvalidCaptureMode(value.to_string())),
        }
    }
}
