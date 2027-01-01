mod config;
mod login;
pub mod media;
mod mfa;
pub mod roles;
mod session;

use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderValue, header},
    middleware,
    response::Response,
    routing::{get, post},
};
pub use config::Auth;

pub fn app(auth: Option<Auth>) -> Router {
    let routes = Router::new()
        .route("/mfa/enroll", post(mfa::enroll))
        .route("/mfa/challenge", post(mfa::challenge))
        .route("/mfa/verify", post(mfa::verify))
        .route("/login", post(login::password))
        .route("/callback", post(login::callback))
        .route("/refresh", post(login::refresh))
        .route("/session", get(session::current))
        .route("/logout", post(session::logout))
        .layer(DefaultBodyLimit::max(8192))
        .layer(middleware::map_response(
            |mut response: Response| async move {
                response
                    .headers_mut()
                    .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
                response
            },
        ))
        .with_state(auth);
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .nest("/auth", routes)
}
