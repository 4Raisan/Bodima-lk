use axum::{
    Json, Router,
    extract::Query,
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use bodima::{Auth, app};
use reqwest::Client;
use serde_json::{Value, json};
use std::collections::HashMap;

async fn serve(service: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, service).await.unwrap() });
    format!("http://{address}")
}

async fn fixture() -> String {
    let provider=Router::new()
      .route("/auth/v1/token",post(|headers:HeaderMap, Query(q):Query<HashMap<String,String>>,Json(body):Json<Value>| async move{
        assert_eq!(headers["apikey"],"sb_publishable_fixture");
        let expected=match q["grant_type"].as_str(){
            "password"=>json!({"email":"a@example.invalid","password":"example"}),
            "pkce"=>json!({"auth_code":"example","code_verifier":"verifier"}),
            "refresh_token"=>json!({"refresh_token":"old"}),
            _=>panic!("unexpected grant")
        };
        if body!=expected{return Err(StatusCode::BAD_REQUEST);}
        Ok(Json(json!({"access_token":"active","refresh_token":"new","expires_in":3600,"extra":"ignored"})))
      }))
      .route("/auth/v1/user",get(|headers:HeaderMap|async move {
        assert_eq!(headers["apikey"],"sb_publishable_fixture");
        match headers["authorization"].to_str().unwrap(){
            "Bearer active"=>Ok(Json(json!({"id":"a","app_metadata":{"bodima_role":"owner"},"user_metadata":{"bodima_role":"admin"}}))),
            "Bearer unassigned"=>Ok(Json(json!({"id":"b","user_metadata":{"bodima_role":"admin"}}))),
            "Bearer outage"=>Err(StatusCode::INTERNAL_SERVER_ERROR),
            _=>Err(StatusCode::FORBIDDEN)
        }
      }))
      .route("/auth/v1/logout",post(|headers:HeaderMap,Query(q):Query<HashMap<String,String>>|async move{
        assert_eq!(headers["authorization"],"Bearer active");
        assert_eq!(q["scope"],"local");
        StatusCode::NO_CONTENT
      }));
    let auth = Auth::new(&serve(provider).await, "sb_publishable_fixture").unwrap();
    serve(app(Some(auth))).await
}

#[tokio::test]
async fn health_works_without_credentials_and_auth_fails_closed() {
    let url = serve(app(None)).await;
    let client = Client::new();
    assert_eq!(
        client
            .get(format!("{url}/health"))
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap(),
        "ok"
    );
    assert_eq!(
        client
            .get(format!("{url}/auth/session"))
            .bearer_auth("active")
            .send()
            .await
            .unwrap()
            .status(),
        503
    );
}

#[tokio::test]
async fn login_callback_refresh_and_local_logout() {
    let url = fixture().await;
    let client = Client::new();
    for (path, input) in [
        (
            "login",
            json!({"email":"a@example.invalid","password":"example"}),
        ),
        (
            "callback",
            json!({"auth_code":"example","code_verifier":"verifier"}),
        ),
        ("refresh", json!({"refresh_token":"old"})),
    ] {
        let response = client
            .post(format!("{url}/auth/{path}"))
            .json(&input)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        assert_eq!(response.headers()["cache-control"], "no-store");
        assert_eq!(
            response.json::<Value>().await.unwrap(),
            json!({"access_token":"active","refresh_token":"new","expires_in":3600})
        );
    }
    assert_eq!(
        client
            .post(format!("{url}/auth/logout"))
            .bearer_auth("active")
            .send()
            .await
            .unwrap()
            .status(),
        204
    );
}

#[tokio::test]
async fn trusts_only_provider_app_metadata() {
    let url = format!("{}/auth/session", fixture().await);
    let client = Client::new();
    for (token, expected) in [
        ("active", json!({"id":"a","role":"owner"})),
        ("unassigned", json!({"id":"b","role":null})),
    ] {
        let response = client.get(&url).bearer_auth(token).send().await.unwrap();
        assert_eq!(response.json::<Value>().await.unwrap(), expected);
    }
}

#[tokio::test]
async fn rejects_invalid_sessions_and_distinguishes_provider_failure() {
    let url = format!("{}/auth/session", fixture().await);
    let client = Client::new();
    for (header, status) in [
        ("Basic bad", 401),
        ("Bearer expired", 401),
        ("Bearer outage", 502),
    ] {
        let response = client
            .get(&url)
            .header("authorization", header)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), status);
        assert_eq!(response.headers()["cache-control"], "no-store");
        assert!(response.bytes().await.unwrap().is_empty());
    }
}

#[tokio::test]
async fn rejects_bad_password_and_role_injection() {
    let url = format!("{}/auth/login", fixture().await);
    let client = Client::new();
    for (input, status) in [
        (json!({"email":"a@example.invalid","password":"wrong"}), 401),
        (
            json!({"email":"a@example.invalid","password":"example","role":"admin"}),
            422,
        ),
    ] {
        assert_eq!(
            client
                .post(&url)
                .json(&input)
                .send()
                .await
                .unwrap()
                .status(),
            status
        );
    }
}

#[test]
fn rejects_insecure_remote_origin_and_secret_keys() {
    assert!(Auth::new("http://example.invalid", "sb_publishable_fixture").is_err());
    assert!(Auth::new("https://example.invalid", "sb_secret_fixture").is_err());
}
