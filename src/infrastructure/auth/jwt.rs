use jsonwebtoken::{
    Algorithm, DecodingKey, Validation, decode,
    errors::{Error as JwtError, ErrorKind},
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    application::auth::{AuthError, TokenValidator},
    domain::auth::AuthUser,
};

#[derive(Debug, Deserialize)]
struct Claims {
    sub: String,
    email: String,
    perms: Vec<String>,
    exp: usize,
    aud: String,
    iss: String,
}

pub struct JwtRs256Validator {
    decoding_key: DecodingKey,
}

impl JwtRs256Validator {
    pub fn from_pem(public_pem: &[u8]) -> Result<Self, AuthError> {
        let decoding_key =
            DecodingKey::from_rsa_pem(public_pem).map_err(|_| AuthError::InvalidToken)?;

        Ok(Self { decoding_key })
    }
}

impl TokenValidator for JwtRs256Validator {
    fn validate(&self, token: &str) -> Result<AuthUser, AuthError> {
        let mut validation = Validation::new(Algorithm::RS256);

        validation.set_required_spec_claims(&["exp", "iat", "sub"]);
        validation.set_audience(&["authClients"]);
        validation.set_issuer(&["authService"]);
        validation.leeway = 60;

        let data = decode::<Claims>(token, &self.decoding_key, &validation).map_err(|error| {
            tracing::error!("JWT validation error: {:?}", error);
            map_decode_error(error)
        })?;

        Ok(AuthUser {
            user_id: Uuid::parse_str(&data.claims.sub).map_err(|_| AuthError::InvalidToken)?,
            email: data.claims.email,
            perms: data.claims.perms,
        })
    }
}

fn map_decode_error(error: JwtError) -> AuthError {
    match error.kind() {
        ErrorKind::ExpiredSignature => AuthError::Expired,
        _ => AuthError::InvalidToken,
    }
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use jsonwebtoken::{
        EncodingKey, Header, encode,
        errors::{Error as JwtError, ErrorKind},
    };
    use serde_json::{Value, json};
    use uuid::Uuid;

    use crate::application::auth::{AuthError, TokenValidator};

    use super::{JwtRs256Validator, map_decode_error};

    const TEACHER_PERMISSION_ID: &str = "61817bfd-4f48-4084-ba52-c6edb040d9f7";
    const TEST_PRIVATE_PEM: &[u8] = include_bytes!("test_keys/private.pem");
    const TEST_PUBLIC_PEM: &[u8] = include_bytes!("test_keys/public.pem");

    fn validator() -> JwtRs256Validator {
        JwtRs256Validator::from_pem(TEST_PUBLIC_PEM).unwrap()
    }

    fn encode_test_token(claims: Value) -> String {
        let encoding_key = EncodingKey::from_rsa_pem(TEST_PRIVATE_PEM)
            .expect("Failed to parse private key for JWT test");

        encode(
            &Header::new(jsonwebtoken::Algorithm::RS256),
            &claims,
            &encoding_key,
        )
        .expect("Failed to encode JWT test token")
    }

    fn now_timestamp() -> usize {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as usize
    }

    fn valid_claims(user_id: Uuid) -> Value {
        let now = now_timestamp();

        json!({
            "sub": user_id,
            "email": "teacher@example.com",
            "perms": [TEACHER_PERMISSION_ID],
            "iat": now,
            "exp": now + 300,
            "aud": "authClients",
            "iss": "authService"
        })
    }

    #[test]
    fn rejects_invalid_public_key_pem() {
        let result = JwtRs256Validator::from_pem(b"not-a-public-key");

        assert!(matches!(result, Err(AuthError::InvalidToken)));
    }

    #[test]
    fn maps_expired_signature_to_expired_error() {
        let error = JwtError::from(ErrorKind::ExpiredSignature);

        assert_eq!(map_decode_error(error), AuthError::Expired);
    }

    #[test]
    fn maps_other_decode_errors_to_invalid_token() {
        let error = JwtError::from(ErrorKind::InvalidSignature);

        assert_eq!(map_decode_error(error), AuthError::InvalidToken);
    }

    #[test]
    fn rejects_malformed_token() {
        assert_eq!(
            validator().validate("not-a-jwt"),
            Err(AuthError::InvalidToken)
        );
    }

    #[test]
    fn validates_rs256_token_and_extracts_authenticated_user() {
        let user_id = Uuid::new_v4();
        let token = encode_test_token(valid_claims(user_id));

        let user = validator().validate(&token).unwrap();

        assert_eq!(user.user_id, user_id);
        assert_eq!(user.email, "teacher@example.com");
        assert!(user.has_permission(TEACHER_PERMISSION_ID));
    }

    #[test]
    fn rejects_expired_rs256_token() {
        let mut claims = valid_claims(Uuid::new_v4());
        claims["exp"] = json!(now_timestamp() - 120);
        let token = encode_test_token(claims);

        assert_eq!(validator().validate(&token), Err(AuthError::Expired));
    }

    #[test]
    fn rejects_token_with_altered_signature() {
        let token = encode_test_token(valid_claims(Uuid::new_v4()));
        let mut parts: Vec<String> = token.split('.').map(str::to_string).collect();
        let replacement = if parts[2].starts_with('A') { "B" } else { "A" };
        parts[2].replace_range(0..1, replacement);
        let altered_token = parts.join(".");

        assert_eq!(
            validator().validate(&altered_token),
            Err(AuthError::InvalidToken)
        );
    }

    #[test]
    fn rejects_token_with_wrong_audience() {
        let mut claims = valid_claims(Uuid::new_v4());
        claims["aud"] = json!("anotherClient");
        let token = encode_test_token(claims);

        assert_eq!(validator().validate(&token), Err(AuthError::InvalidToken));
    }

    #[test]
    fn rejects_token_with_wrong_issuer() {
        let mut claims = valid_claims(Uuid::new_v4());
        claims["iss"] = json!("anotherService");
        let token = encode_test_token(claims);

        assert_eq!(validator().validate(&token), Err(AuthError::InvalidToken));
    }

    #[test]
    fn rejects_token_without_subject() {
        let mut claims = valid_claims(Uuid::new_v4());
        claims.as_object_mut().unwrap().remove("sub");
        let token = encode_test_token(claims);

        assert_eq!(validator().validate(&token), Err(AuthError::InvalidToken));
    }

    #[test]
    fn rejects_token_with_non_uuid_subject() {
        let mut claims = valid_claims(Uuid::new_v4());
        claims["sub"] = json!("not-a-uuid");
        let token = encode_test_token(claims);

        assert_eq!(validator().validate(&token), Err(AuthError::InvalidToken));
    }

    #[test]
    fn authenticated_user_does_not_gain_unlisted_permission() {
        let mut claims = valid_claims(Uuid::new_v4());
        claims["perms"] = json!(["unknown-permission-id"]);
        let token = encode_test_token(claims);

        let user = validator().validate(&token).unwrap();

        assert!(!user.has_permission(TEACHER_PERMISSION_ID));
    }
}
