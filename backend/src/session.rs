use crate::{Auth, config::send, roles::Role};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct User {
    id: String,
    app_metadata: Option<Metadata>,
}
#[derive(Deserialize)]
struct Metadata {
    bodima_role: Option<String>,
}
#[derive(Serialize)]
pub(crate) struct Session {
    id: String,
    role: Option<Role>,
}

pub(crate) fn bearer(headers: &HeaderMap) -> Result<&str, StatusCode> {
    let mut values = headers.get_all(AUTHORIZATION).iter();
    let (scheme, token) = values
        .next()
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split_once(' '))
        .ok_or(StatusCode::UNAUTHORIZED)?;
    if values.next().is_some()
        || !scheme.eq_ignore_ascii_case("Bearer")
        || token.is_empty()
        || token.contains(char::is_whitespace)
    {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok(token)
}

pub(crate) async fn current(
    State(auth): State<Option<Auth>>,
    headers: HeaderMap,
) -> Result<Json<Session>, StatusCode> {
    let token = bearer(&headers)?;
    let auth = auth.ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    let request = auth
        .client
        .get(format!("{}/user", auth.base))
        .bearer_auth(token);
    let user = send(request)
        .await?
        .json::<User>()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    if user.id.trim().is_empty() {
        return Err(StatusCode::BAD_GATEWAY);
    }
    let role = user
        .app_metadata
        .and_then(|m| m.bodima_role)
        .as_deref()
        .and_then(Role::from_provider);
    Ok(Json(Session { id: user.id, role }))
}

pub(crate) async fn logout(
    State(auth): State<Option<Auth>>,
    headers: HeaderMap,
) -> Result<StatusCode, StatusCode> {
    let token = bearer(&headers)?;
    let auth = auth.ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    send(
        auth.client
            .post(format!("{}/logout?scope=local", auth.base))
            .bearer_auth(token),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
