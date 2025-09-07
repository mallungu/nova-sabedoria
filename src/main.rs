use axum::{Router, routing::get};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {

    let app = Router::new().route("/", get("ola axum"));
    let listener = TcpListener::bind("localhost:8080").await.expect("Erro");
    println!("Rodando em http://127.0.0.1:8080");
    axum::serve(listener, app).await.unwrap();
}
