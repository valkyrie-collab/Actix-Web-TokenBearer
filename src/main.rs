use actix_web::{App, HttpResponse, HttpServer, web, get};
use actix_cors::Cors;
use actix_web::web::service;
use actix_web_httpauth::middleware::HttpAuthentication;
use sqlx::postgres::{PgPool, PgPoolOptions};
use jsonauthtoken::database::Database;
use jsonauthtoken::authenticator;
use jsonauthtoken::{signin, signup};

#[get("/print-hello")]
async fn pnt_hello() -> HttpResponse{
    HttpResponse::Ok().body("Hello this is authorized access")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let url: String = String::from("postgres://postgres:postgres30082004@localhost:5432/users");
    let dp: PgPool = PgPoolOptions::default().max_connections(1).connect(&url).await.unwrap();
    let web_database: web::Data<Database> = web::Data::new(Database::new(dp));

    HttpServer::new(move|| {
        let cors: Cors = Cors::default()
            .allowed_origin("http://localhost:5173")
            .allowed_headers([actix_web::http::header::CONTENT_TYPE, actix_web::http::header::AUTHORIZATION])
            .allowed_methods(["GET", "POST", "DELETE"])
            .max_age(3600);
        let json_data: web::JsonConfig = web::JsonConfig::default().limit(262000)
            .error_handler(|e, _r| {
                actix_web::error::InternalError::from_response(e, HttpResponse::BadRequest().body("error")).into()
            });
        let auth_filter = HttpAuthentication::bearer(authenticator::jwt_validator);

        App::new().app_data(web::Data::clone(&web_database))
            .app_data(json_data)
            .wrap(cors)
            .service(
                web::scope("/authentication")
                    .service(signup::sign_up)
                    .service(signin::sign_in)
            )
            .service(
                web::scope("/api")
                    .wrap(auth_filter)
                    .service(pnt_hello)
            )
    }).bind(("localhost", 8080))?
        .run().await
}
