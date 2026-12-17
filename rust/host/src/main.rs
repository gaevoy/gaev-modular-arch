use std::env;

use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let addr = env::var("ADDR").unwrap_or_else(|_| "127.0.0.1:5000".to_owned());
    let listener = TcpListener::bind(&addr).await?;
    println!("Listening on http://{addr} — Swagger UI: http://{addr}/swagger/");

    axum::serve(listener, host::app(host::Services::new())).await
}
