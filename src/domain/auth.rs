// Como dominio se sabe que existen un usuario autentica, no cómo
use uuid::Uuid;
pub struct AuthUser {
    pub user_id: Uuid,
    pub email: String,
    pub perms: Vec<String>,
}