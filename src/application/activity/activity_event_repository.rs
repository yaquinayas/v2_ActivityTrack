pub trait ActivityEventRepository {
    fn exists(
        &self,
        event_id: Uuid,
    ) -> Result<bool, ApplicationError>;

    fn save(
        &self,
        event: &ActivityEvent,
    ) -> Result<(), ApplicationError>;
}