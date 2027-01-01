use crate::{Auth, config::send, login::Tokens, session::bearer};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub(crate) struct Enrollment {
    id: String,
    totp: Totp,
}
#[derive(Deserialize, Serialize)]
struct Totp {
    uri: String,
}
#[derive(Deserialize, Serialize)]
pub(crate) struct Challenge {
    id: String,
    expires_at: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Factor {
    factor_id: String,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Proof {
    #[serde(skip_serializing)]
    factor_id: String,
    challenge_id: String,
    code: String,
}

fn request(
    auth: Option<Auth>,
    headers: &HeaderMap,
    path: &str,
) -> Result<reqwest::RequestBuilder, StatusCode> {
    let token = bearer(headers)?;
    let auth = auth.ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(auth
        .client
        .post(format!("{}/factors{}", auth.base, path))
        .bearer_auth(token))
}
fn validate(id: &str) -> Result<(), StatusCode> {
    if id.len() != 36
        || !id.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    Ok(())
}
pub(crate) async fn enroll(
    State(auth): State<Option<Auth>>,
    headers: HeaderMap,
) -> Result<Json<Enrollment>, StatusCode> {
    let req = request(auth, &headers, "")?
        .json(&std::collections::BTreeMap::from([("factor_type", "totp")]));
    let data = send(req)
        .await?
        .json::<Enrollment>()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    if validate(&data.id).is_err() || !data.totp.uri.starts_with("otpauth://totp/") {
        return Err(StatusCode::BAD_GATEWAY);
    }
    Ok(Json(data))
}
pub(crate) async fn challenge(
    State(auth): State<Option<Auth>>,
    headers: HeaderMap,
    Json(input): Json<Factor>,
) -> Result<Json<Challenge>, StatusCode> {
    validate(&input.factor_id)?;
    let req = request(auth, &headers, &format!("/{}/challenge", input.factor_id))?
        .json(&std::collections::BTreeMap::<String, String>::new());
    let data = send(req)
        .await?
        .json::<Challenge>()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    if validate(&data.id).is_err() {
        return Err(StatusCode::BAD_GATEWAY);
    }
    Ok(Json(data))
}
pub(crate) async fn verify(
    State(auth): State<Option<Auth>>,
    headers: HeaderMap,
    Json(input): Json<Proof>,
) -> Result<Json<Tokens>, StatusCode> {
    validate(&input.factor_id)?;
    validate(&input.challenge_id)?;
    if input.code.len() != 6 || !input.code.bytes().all(|b| b.is_ascii_digit()) {
        return Err(StatusCode::BAD_REQUEST);
    }
    let req = request(auth, &headers, &format!("/{}/verify", input.factor_id))?.json(&input);
    crate::login::read_tokens(req).await
}
