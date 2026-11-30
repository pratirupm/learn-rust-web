use std::path::Path;
use std::sync::Arc;

use todo_web_auth::{Config, ConsoleMailer, app_with};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    let port = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(3000);
    let database_path = std::env::var("DATABASE_PATH").unwrap_or_else(|_| "todos.db".to_string());
    let base_url = std::env::var("BASE_URL").unwrap_or_else(|_| format!("http://127.0.0.1:{port}"));
    let secure_cookies = std::env::var("SECURE_COOKIES")
        .ok()
        .is_some_and(|value| value == "1" || value.eq_ignore_ascii_case("true"));

    let pool = todo_web_auth::db::init(Path::new(&database_path)).await?;
    let config = Config {
        base_url,
        secure_cookies,
    };

    // Reset tokens travel in request paths, so this app does not log request URIs.
    let app = app_with(pool, config, Arc::new(ConsoleMailer));

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    tracing::info!("listening on http://{}", listener.local_addr()?);

    let shutdown = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown)
        .await?;

    Ok(())
}
