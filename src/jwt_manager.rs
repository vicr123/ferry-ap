use std::sync::Arc;
use anyhow::Error;
use jwt_simple::algorithms::{HS256Key, MACLike};
use jwt_simple::claims::JWTClaims;
use jwt_simple::prelude::Serialize;
use serde::de::DeserializeOwned;

#[derive(Clone)]
pub struct JwtManager {
    secret: Arc<HS256Key>,
}

impl JwtManager {
    pub fn new() -> JwtManager {
        JwtManager {
            secret: Arc::new(HS256Key::generate()),
        }
    }

    pub fn sign<CustomClaims: Serialize>(
        &self,
        claims: JWTClaims<CustomClaims>,
    ) -> Result<String, Error> {
        self.secret.authenticate::<CustomClaims>(claims)
    }

    pub fn verify<CustomClaims: DeserializeOwned>(
        &self,
        token: &str,
    ) -> Result<JWTClaims<CustomClaims>, Error> {
        self.secret.verify_token::<CustomClaims>(token, None)
    }
}
