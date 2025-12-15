mod auth;
mod entities;
mod models;
mod routes;

use actix_files::Files;
use actix_web::{App, HttpServer, web};
use dotenvy::dotenv;
use sea_orm::Database;
use std::env;
use tera::Tera;

use crate::auth::JwtMiddleware;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL no está en .env");
    let host = env::var("HOST").unwrap_or("127.0.0.1".to_string());
    let port: u16 = env::var("PORT")
        .unwrap_or("3000".to_string())
        .parse()
        .unwrap();

    let db = Database::connect(&database_url)
        .await
        .expect("DB connection failed");

    let tera = Tera::new("src/templates/**/*").unwrap();

    println!("==============================================");
    println!("🚀 Servidor iniciado correctamente");
    println!("🌐 URL: http://{}:{}", host, port);
    println!("🛑 Para detener el servidor presiona: Ctrl + C");
    println!("==============================================");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(db.clone()))
            .app_data(web::Data::new(tera.clone()))
            .service(Files::new("/static", "src/static"))

            /* ============================
               RUTAS PÚBLICAS
               ============================ */
            .route("/login", web::post().to(routes::login))

            /* ============================
               RUTAS PROTEGIDAS (JWT)
               ============================ */
            .route("/", web::get().to(routes::index).wrap(JwtMiddleware))
            .route("/edit/{id}", web::get().to(routes::edit_form).wrap(JwtMiddleware))
            .route("/add", web::post().to(routes::add_task).wrap(JwtMiddleware))
            .route("/update/{id}", web::post().to(routes::update_task).wrap(JwtMiddleware))
            .route("/delete/{id}", web::get().to(routes::delete_task).wrap(JwtMiddleware))
            .route("/toggle/{id}", web::get().to(routes::toggle_task).wrap(JwtMiddleware))

            /* ============================
               DEFAULT 404
               ============================ */
            .default_service(web::route().to(routes::not_found))
    })
    .bind((host.as_str(), port))?
    .run()
    .await
}
