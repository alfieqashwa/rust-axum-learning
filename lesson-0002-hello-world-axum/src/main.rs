use axum::{routing::get, Router, extract::Path};
use std::net::SocketAddr;

async fn hello_world() -> &'static str {
    "Hello, Axum! 🦀"
}

async fn greet(Path(name): Path<String>) -> String {
    format!("Halo, {}! Selamat belajar Axum! 🚀", name)
}

async fn health_check() -> &'static str {
    "OK"
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(hello_world))
        .route("/greet/:name", get(greet))
        .route("/health", get(health_check));

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("🚀 Server running on http://localhost:3000");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
