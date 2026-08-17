use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ActivityDomainError {
    #[error("Invalid capture mode: {0}.")]
    InvalidCaptureMode(String),
    #[error("Invalid session state transition.")]
    InvalidStateTransition,

    #[error("Session is already completed.")]
    SessionCompleted,

    #[error("Session is cancelled.")]
    SessionCancelled,

    #[error("Activity segment overlaps another segment.")]
    SegmentOverlap,

    #[error("Segment not found.")]
    SegmentNotFound,

    #[error("Invalid segment time range.")]
    InvalidSegmentRange,

    #[error("Invalid session range.")]
    InvalidSessionRange,

    #[error("Session already has an active segment.")]
    ActiveSegmentAlreadyExists,

    #[error("No active segment.")]
    NoActiveSegment,

    #[error("Duplicate event.")]
    DuplicateEvent,

    #[error("Invalid event sequence.")]
    InvalidEventSequence,

    #[error("Invalid resume event.")]
    InvalidResumeEvent,

    #[error("No previous activity found to resume.")]
    NoPreviousActivity,

    #[error("Estado invalido: {0}")]
    InvalidSessionState(String),
}
