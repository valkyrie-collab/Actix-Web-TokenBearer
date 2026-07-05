use actix_web::{post, web, HttpResponse, body};
use bcrypt::verify;
use base64::{Engine as _, engine::general_purpose};
use jsonwebtoken::{encode, Header, EncodingKey};
use std::time::{SystemTime, UNIX_EPOCH};
use crate::authenticator::Claims;
use crate::signup;
use crate::users::Users;
use crate::database::Database;

#[post("/user-sign-in")]
pub async fn sign_in(db: web::Data<Database>, user: web::Json<Users>) -> HttpResponse {
    let encoded_username: String = general_purpose::STANDARD.encode(&user.username);
    let response: HttpResponse = signup::get_user(&db, encoded_username).await;
    let user_bytes: web::Bytes = body::to_bytes(response.into_body()).await.expect("Error in extracting value");

    let db_user: Users = if let Ok(xu) = serde_json::from_slice(&user_bytes) {
        xu
    } else {
        return HttpResponse::NotFound().body("User not found");
    };

    let is_valid_pass: bool = match verify(&user.password, &db_user.password) {
        Ok(v) => v,
        Err(er) => return HttpResponse::InternalServerError().body("Error while verifying the pass"),
    };

    if !is_valid_pass {
        return HttpResponse::Unauthorized().body("Unauthorized access");
    }

    let security_key: &str = "SR5zS0i1ds8B97TBaPUCk1OVSMFKQUbzKoUSgtNd9uc=";
    let sys_time: usize = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as usize;
    let exp: usize = sys_time + (3600 * 48);
    let claims: Claims = Claims::new(db_user.username.clone(), db_user.role.clone(), exp);

    match encode(&Header::default(), &claims, &EncodingKey::from_secret(security_key.as_bytes())) {
        Ok(xtn) => HttpResponse::Ok().json(serde_json::json!({"token": xtn})),
        Err(er) => HttpResponse::InternalServerError().body(format!("Exited with error: {}", er)),
    }

}