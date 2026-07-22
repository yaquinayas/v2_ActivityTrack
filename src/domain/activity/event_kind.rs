#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityEventType {
    SessionStarted,

    SessionPaused,

    SessionResumed,

    SessionCompleted,

    ActivitySelected,

    ActivityEdited,

    ActivityDeleted,

    SessionEdited,
}