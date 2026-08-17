#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActivityEventKind {
    SessionStarted,
    SessionPaused,
    SessionResumed,
    SessionCompleted,
    SessionCancelled,

    ActivitySelected,
    ActivityEdited,
    ActivityDeleted,
    ActivityStarted,

    SessionEdited,
}
