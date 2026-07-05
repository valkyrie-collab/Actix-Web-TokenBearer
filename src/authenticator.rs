use actix_web_httpauth::extractors::bearer::BearerAuth;
use actix_web_httpauth::middleware::HttpAuthentication;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use actix_web::HttpMessage;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub role: Vec<String>,
    pub exp: usize,
}

impl Claims {
    pub fn new(s: String, r: Vec<String>, e: usize) -> Claims {
        Claims {sub: s, role: r, exp: e}
    }
}

pub async fn jwt_validator(req: actix_web::dev::ServiceRequest, crdtials: BearerAuth) -> Result<actix_web::dev::ServiceRequest, (actix_web::Error, actix_web::dev::ServiceRequest)> {
    let security_key = "SR5zS0i1ds8B97TBaPUCk1OVSMFKQUbzKoUSgtNd9uc=";
    let decoded_result: Result<jsonwebtoken::TokenData<Claims>, jsonwebtoken::errors::Error> = decode(
        crdtials.token(), &DecodingKey::from_secret(security_key.as_bytes()), &Validation::default()
    );

    match decoded_result {
        Ok(token_data) => {
            req.extensions_mut().insert(token_data.claims);
            Ok(req)
        }
        Err(_er) => {
            let err: actix_web::error::Error = actix_web::error::ErrorUnauthorized("Invalid or expired token");
            Err((err, req))
        }
    }

}