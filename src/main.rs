pub mod database;
pub mod handlers;
pub mod models;
pub mod routes;

use axum::{Extension, Router, routing::get};

async fn hello() -> &'static str {
    "Server Running at port 3000"
}

#[tokio::main]
async fn main() {
    let client = database::connect().await.unwrap();

    let app = Router::new()
        .route("/", get(hello))
        .merge(routes::auth::auth_routes())
        .layer(Extension(client));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
