#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await?;
    axum::serve(
        listener,
        axum::Router::new().route("/health", axum::routing::get(|| async { "ok" })),
    )
    .await
}
