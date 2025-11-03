#![allow(unused)]

use axum::Router;
use axum::response::Html;
use axum::routing::get;
use tokio::net::TcpListener;
#[tokio::main]
async fn main() {
    let routes_hello = Router::new().route(
        "/hello",
        get(|| async {Html("Hello <strong>World</strong>")}),
    );
    println!("->> LISTENING on 127.0.0.1:8080\n");
    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    axum::serve(listener, routes_hello).await.unwrap();
    // Server::bind(&addr)
    // .serve()
    // .await
    // .unwrap();
}
