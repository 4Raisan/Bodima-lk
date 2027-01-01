#[tokio::main]
async fn main() -> std::io::Result<()> {
    let auth = bodima::Auth::from_env().map_err(std::io::Error::other)?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await?;
    axum::serve(listener, bodima::app(auth)).await
}
