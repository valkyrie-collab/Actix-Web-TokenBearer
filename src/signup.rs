use actix_web::{get, post, delete, HttpResponse, web};
use sqlx::postgres::{PgPool, PgQueryResult};
use crate::database::Database;
use crate::users::Users;
use bcrypt::{hash, DEFAULT_COST};
use base64::{Engine as _, engine::general_purpose};
use sqlx::Row;

#[post("/user-sign-up")]
pub async fn sign_up(db: web::Data<Database>, user_json: web::Json<Users>) -> HttpResponse {
    let password: String = if let Ok(xp) = hash(user_json.password.clone(), DEFAULT_COST) {
        xp
    } else {
        return HttpResponse::InternalServerError().body("Cannot encrypt the password abborting");
    };
    let sql_query: &str = "insert into users (username, password, role) values ($1, $2, $3)";
    let result: Result<PgQueryResult, sqlx::error::Error> = sqlx::query(sql_query)
        .bind(user_json.username.clone()).bind(password).bind(user_json.role.clone())
        .execute(&db.database_pool).await;

    match result {
        Ok(xr) => {
            HttpResponse::Accepted().body(format!("Your user detail has been saved successfully: {:?}", xr))
        }
        Err(xe) => {
            HttpResponse::BadRequest().body(format!("your user detail not saved exited with error: {}", xe))
        }
    }

}

pub async fn get_user(db: &web::Data<Database>, un: String) -> HttpResponse {
    let sql_query: &str = "select * from users where users.username = $1";
    let username_byte: Vec<u8> = if let Ok(xu) = general_purpose::STANDARD.decode(un) {
        xu
    } else {
        return HttpResponse::BadRequest().body("Corrupted encoded username");
    };
    let username: String = String::from_utf8(username_byte).unwrap();
    let result: Result<Option<Users>, sqlx::error::Error> = sqlx::query_as(sql_query).bind(username)
        .fetch_optional(&db.database_pool).await;

    match result {
        Ok(or) => {
            match or {
                Some(sor) => {
                    HttpResponse::Found().json(sor)
                }
                None => {
                    HttpResponse::BadRequest().body("Exited. Nothing found")
                }
            }
        }
        Err(xe) => {
            HttpResponse::BadRequest().body(format!("Exited with error: {}", xe))
        }
    }

}

#[delete("/delete_user/{un}")]
pub async fn delete_user(db: web::Data<Database>, un: web::Path<String>) -> HttpResponse {
    let username_byte: Vec<u8> = if let Ok(xu) = general_purpose::STANDARD.decode(un.into_inner()) {
        xu
    } else {
        return HttpResponse::BadRequest().body("Corrupted encoded username");
    };
    let username: String = String::from_utf8(username_byte).unwrap();

    let sql_query: &str = "select exists (select 1 from users where username = $1)";
    let result: Result<bool, sqlx::error::Error> = sqlx::query(sql_query).bind(&username)
        .fetch_one(&db.database_pool).await.map(|xr| xr.get(0));

    match result {
        Ok(xr) => {
            if xr == false {
                return HttpResponse::BadRequest().body(format!("The User with username: {} is already deleted", username));
            }
        }
        Err(xe) => {
            return HttpResponse::BadRequest().body(format!("Exited with error: {}", xe));
        }
    }

    let sql_query: &str = "delete from users where username = $1";
    let result: Result<PgQueryResult, sqlx::error::Error> = sqlx::query(sql_query).bind(&username)
        .execute(&db.database_pool).await;

    match result {
        Ok(_xp) => {
            HttpResponse::Accepted().body(format!("Successfully deleted user with username: {}", &username))
        }
        Err(xe) => {
            HttpResponse::BadRequest().body(format!("Exited with error: {}", xe))
        }
    }

}