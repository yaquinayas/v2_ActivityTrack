use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::teacher::Teacher;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpsertTeacherDto {
    pub email: String,
}

impl UpsertTeacherDto {
    pub fn normalized_email(self) -> Result<String, String> {
        let email = self.email.trim().to_lowercase();
        if email.is_empty() || !email.contains('@') {
            return Err("email must be a valid email address.".to_string());
        }
        if email.chars().count() > 255 {
            return Err("email must not exceed 255 characters.".to_string());
        }
        Ok(email)
    }
}

#[derive(Debug, Serialize)]
pub struct TeacherDto {
    pub id: Uuid,
    pub email: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Teacher> for TeacherDto {
    fn from(teacher: Teacher) -> Self {
        Self {
            id: teacher.id,
            email: teacher.email,
            created_at: teacher.created_at,
            updated_at: teacher.updated_at,
        }
    }
}
