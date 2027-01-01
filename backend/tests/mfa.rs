use axum::{
    Json, Router,
    http::{HeaderMap, StatusCode},
    routing::post,
};
use bodima::{Auth, app};
use serde_json::{Value, json};
const ID: &str = "00000000-0000-4000-8000-000000000001";
const C: &str = "00000000-0000-4000-8000-000000000002";
async fn serve(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}")
}
async fn fixture() -> String {
    let provider = Router::new()
        .route(
            "/auth/v1/factors",
            post(|headers: HeaderMap, Json(body): Json<Value>| async move {
                assert_eq!(headers["authorization"], "Bearer user");
                assert_eq!(body, json!({"factor_type":"totp"}));
                Json(json!({"id":ID,"totp":{"uri":"otpauth://totp/example","secret":"ignored"}}))
            }),
        )
        .route(
            &format!("/auth/v1/factors/{ID}/challenge"),
            post(|| async { Json(json!({"id":C,"expires_at":2000000000})) }),
        )
        .route(
            &format!("/auth/v1/factors/{ID}/verify"),
            post(|h: HeaderMap, Json(body): Json<Value>| async move {
                if h["authorization"] != "Bearer user" {
                    return Err(StatusCode::FORBIDDEN);
                }
                match body["code"].as_str() {
                    Some("000001") => Err(StatusCode::BAD_REQUEST),
                    Some("000002") => Err(StatusCode::UNPROCESSABLE_ENTITY),
                    _ if body == json!({"challenge_id":C,"code":"012345"}) => Ok(Json(
                        json!({"access_token":"new","refresh_token":"next","expires_in":900}),
                    )),
                    _ => Err(StatusCode::FORBIDDEN),
                }
            }),
        );
    let auth = Auth::new(&serve(provider).await, "sb_publishable_fixture").unwrap();
    format!("{}/auth/mfa", serve(app(Some(auth))).await)
}
#[tokio::test]
async fn enroll_challenge_and_verify() {
    let url = fixture().await;
    let client = reqwest::Client::new();
    for (path, body, field, expected) in [
        ("enroll", json!({}), "id", ID),
        ("challenge", json!({"factor_id":ID}), "id", C),
        (
            "verify",
            json!({"factor_id":ID,"challenge_id":C,"code":"012345"}),
            "access_token",
            "new",
        ),
    ] {
        let r = client
            .post(format!("{url}/{path}"))
            .bearer_auth("user")
            .json(&body)
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 200);
        assert_eq!(r.headers()["cache-control"], "no-store");
        let data = r.json::<Value>().await.unwrap();
        assert_eq!(data[field], expected);
        assert!(data.pointer("/totp/secret").is_none());
    }
}
#[tokio::test]
async fn reject_missing_identity_invalid_expired_or_cross_account_challenges() {
    let url = fixture().await;
    let client = reqwest::Client::new();
    assert_eq!(
        client
            .post(format!("{url}/enroll"))
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
    for (user, id, code, status) in [
        ("user", ID, "000001", 401),
        ("user", ID, "000002", 401),
        ("other", ID, "012345", 401),
        ("user", "../user", "012345", 400),
        ("user", ID, "12ab56", 400),
    ] {
        let r = client
            .post(format!("{url}/verify"))
            .bearer_auth(user)
            .json(&json!({"factor_id":id,"challenge_id":C,"code":code}))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), status);
        assert!(r.bytes().await.unwrap().is_empty());
    }
}
