use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use serde::Serialize;

// Define a struct for the API response
#[derive(Serialize)]
struct ApiResponse {
    message: String,
}

// Define a route for the API
// async fn manual_hello() -> impl Responder {
//     HttpResponse::Ok().body("Hey there!")
// }

#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello world!")
}

#[post("/echo")]
async fn echo(req_body: String) -> impl Responder {
    HttpResponse::Ok().body(req_body)
}

#[get("/health")]
async fn health() -> impl Responder {
    web::Json(ApiResponse {
        message: "API is running".to_string(),
    })
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(hello)
            .service(echo)
            .service(health)
    })
    .bind(("127.0.0.1", 3334))?
    .run()
    .await
}
