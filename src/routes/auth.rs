use crate::handlers::auth::logout;
use crate::handlers::auth::{login, register};
use axum::{Router, routing::post};

pub fn auth_routes() -> Router {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/logout", post(logout))
}
