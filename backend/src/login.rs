use crate::{Auth, config::send};
use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Password {
    email: String,
    password: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Callback {
    auth_code: String,
    code_verifier: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Refresh {
    refresh_token: String,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Tokens {
    access_token: String,
    refresh_token: String,
    expires_in: u64,
}
type ResultTokens = Result<Json<Tokens>, StatusCode>;

async fn exchange(auth: Option<Auth>, grant: &str, input: impl Serialize) -> ResultTokens {
    let auth = auth.ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let request = auth
        .client
        .post(format!("{}/token", auth.base))
        .query(&[("grant_type", grant)])
        .json(&input);
    read_tokens(request).await
}
pub(crate) async fn read_tokens(request: reqwest::RequestBuilder) -> ResultTokens {
    let tokens = send(request)
        .await?
        .json::<Tokens>()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    if tokens.expires_in == 0 || tokens.access_token.is_empty() || tokens.refresh_token.is_empty() {
        return Err(StatusCode::BAD_GATEWAY);
    }
    Ok(Json(tokens))
}

pub(crate) async fn password(
    State(auth): State<Option<Auth>>,
    Json(input): Json<Password>,
) -> ResultTokens {
    if input.email.trim().is_empty() || input.password.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    exchange(auth, "password", input).await
}
pub(crate) async fn callback(
    State(auth): State<Option<Auth>>,
    Json(input): Json<Callback>,
) -> ResultTokens {
    if input.auth_code.is_empty() || input.code_verifier.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    exchange(auth, "pkce", input).await
}
pub(crate) async fn refresh(
    State(auth): State<Option<Auth>>,
    Json(input): Json<Refresh>,
) -> ResultTokens {
    if input.refresh_token.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    exchange(auth, "refresh_token", input).await
}
