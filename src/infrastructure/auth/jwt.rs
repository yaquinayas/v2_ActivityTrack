//Infraestructura concreta de validación de tokens JWT con RS256, clave, algoritmos
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use uuid::Uuid;

use crate::{
    application::auth::{AuthError, TokenValidator},
    domain::auth::AuthUser,
};

use serde::Deserialize;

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
    pub decoding_key: DecodingKey,
}
impl TokenValidator for JwtRs256Validator {
    fn validate(&self, token: &str) -> Result<AuthUser, AuthError> {
        let mut validation = Validation::new(Algorithm::RS256);
        
        // 🔹 Alinear EXACTO con AuthService
        validation.set_required_spec_claims(&["exp", "iat", "sub"]);
        validation.set_audience(&["authClients"]);
  

        // 🔹 ESTE VALOR DEBE COINCIDIR con cfg.service_name del Auth
        validation.set_issuer(&["authService"]);

        // 🔹 Tolerancia de reloj (MUY IMPORTANTE)
        validation.leeway = 60;
        
        let data = decode::<Claims>(token, &self.decoding_key, &validation)
             .map_err(|e| {
                tracing::error!("JWT validation error: {:?}", e);
                AuthError::InvalidToken
            })?; 

        Ok(AuthUser {
            user_id: Uuid::parse_str(&data.claims.sub)
                .map_err(|_| AuthError::InvalidToken)?,
            email: data.claims.email,
            perms: data.claims.perms,
        })
    }
}


