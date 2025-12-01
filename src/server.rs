use std::io;
use actix_web::{App, HttpResponse, HttpServer, post, web::Form};
use serde::Deserialize;

#[derive(Deserialize)]
struct Login {
    username: String,
    password: String
}

#[post("/")]
async fn index(login: Form<Login>) -> HttpResponse {
    HttpResponse::Ok().body(format!("Hello {} with password {}", login.username, login.password))
}

pub async fn start() -> io::Result<()> {
    println!("Starting server...");
    HttpServer::new(|| App::new().service(index))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}