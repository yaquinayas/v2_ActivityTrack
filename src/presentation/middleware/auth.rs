use actix_web::{
    dev::Payload,
    error::ErrorUnauthorized,
    Error,
    FromRequest,
    HttpRequest,
    web,
};
use futures::future::{ready, Ready};
use std::sync::Arc;

use crate::{
    application::auth::TokenValidator,
    domain::auth::AuthUser,
};

pub struct AuthExtractor(pub AuthUser);

impl FromRequest for AuthExtractor {
    type Error = Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        // 1️⃣ Obtener TokenValidator desde app_data
        let validator = match req.app_data::<web::Data<Arc<dyn TokenValidator>>>() {
            Some(v) => v.clone(),
            None => {
                return ready(Err(ErrorUnauthorized("Auth not configured")));
            }
        };

        // 2️⃣ Extraer token del header Authorization
        let token = match req
            .headers()
            .get("Authorization")
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "))
        {
            Some(t) => t,
            None => {
                return ready(Err(ErrorUnauthorized(
                    "Missing or malformed Authorization header",
                )));
            }
        };

        // 3️⃣ Validar token
        match validator.validate(token) {
            Ok(user) => ready(Ok(AuthExtractor(user))),
            Err(_) => ready(Err(ErrorUnauthorized("Invalid token"))),
        }
    }
}