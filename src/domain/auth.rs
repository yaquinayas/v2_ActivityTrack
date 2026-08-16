use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub email: String,
    pub perms: Vec<String>,
}

impl AuthUser {
    pub fn has_permission(&self, permission_id: &str) -> bool {
        self.perms
            .iter()
            .any(|permission| permission == permission_id)
    }
}

#[cfg(test)]
mod tests {
    use super::AuthUser;
    use uuid::Uuid;

    #[test]
    fn has_permission_matches_configured_permission_id() {
        let permission_id = "61817bfd-4f48-4084-ba52-c6edb040d9f7";
        let user = AuthUser {
            user_id: Uuid::new_v4(),
            email: "teacher@example.com".to_string(),
            perms: vec![permission_id.to_string()],
        };

        assert!(user.has_permission(permission_id));
        assert!(!user.has_permission("3306fb9e-0ec3-4acd-9ca1-b21a8ed388ff"));
    }
}
