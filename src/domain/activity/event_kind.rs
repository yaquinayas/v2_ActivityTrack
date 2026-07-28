#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActivityEventKind {
    SessionStarted,
    SessionPaused,
    SessionResumed,
    SessionCompleted,

    ActivitySelected,
    ActivityEdited,
    ActivityDeleted,
    ActivityStarted,
    
    SessionEdited,
}