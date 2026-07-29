pub trait ActivitySessionRepository {
    fn find_by_id(
        &self,
        id: Uuid,
    ) -> Result<Option<ActivitySession>, ApplicationError>;

    fn save(
        &self,
        session: &ActivitySession,
    ) -> Result<(), ApplicationError>;
}