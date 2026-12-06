use actix_web::{get, App, HttpResponse, HttpServer, Responder};
use std::net::TcpListener;

#[get("/")]
async fn index() -> impl Responder {
    HttpResponse::Ok().body("Hello world!")
}

#[get("/movie.swf")]
async fn movie() -> impl Responder {
    let swf_data = include_bytes!("movie.swf");
    HttpResponse::Ok()
        .content_type("application/x-shockwave-flash")
        .body(swf_data.to_vec())
}

pub fn start_internal_server() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();

    // Actix needs a running Tokio runtime to drive the server future, so run
    // it on a dedicated thread with its own runtime instead of spawning onto
    // the (nonexistent) runtime of the caller.
    std::thread::spawn(move || {
        actix_web::rt::System::new().block_on(async move {
            HttpServer::new(|| App::new().service(index).service(movie))
                .listen(listener)
                .unwrap()
                .run()
                .await
                .unwrap();
        });
    });

    println!("Server is running on port {}", port);
    port
}
