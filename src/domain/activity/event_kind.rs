#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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