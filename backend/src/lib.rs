mod config;
use axum::{Router, routing::get};
pub use config::Auth;

pub fn app(auth: Option<Auth>) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .with_state(auth)
}
