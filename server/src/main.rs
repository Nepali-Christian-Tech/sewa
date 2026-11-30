//! `cargo run -p server`: starts the web server.
//! Configuration comes from environment variables; see src/config.rs.

use anyhow::{Context, Result};
use server::app::{AppState, router};
use server::config::Config;
use server::db::Db;
use tracing_subscriber::EnvFilter;

/// `#[tokio::main]` is a macro that starts the async runtime and runs this
/// `async fn` on it. Everything async (the server, the database calls)
/// needs a runtime to drive it.
#[tokio::main]
async fn main() -> Result<()> {
    // Log level from RUST_LOG (for example `RUST_LOG=debug`), default info.
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env()?;
    if !config.static_dir.join("index.html").exists() {
        tracing::warn!(
            dir = %config.static_dir.display(),
            "no index.html in the static folder; build the app with `npm run build` in app/ or set WEBPRESENT_STATIC"
        );
    }

    let db = Db::open(&config.db_path).with_context(|| {
        format!(
            "could not open the database at {}",
            config.db_path.display()
        )
    })?;
    let app = router(AppState { db }, &config.static_dir);

    let listener = tokio::net::TcpListener::bind(config.addr)
        .await
        .with_context(|| format!("could not listen on {}", config.addr))?;
    tracing::info!(addr = %config.addr, db = %config.db_path.display(), "server started");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("server stopped with an error")?;
    tracing::info!("server stopped");
    Ok(())
}

/// Resolves on Ctrl+C, or on SIGTERM from systemd (`systemctl stop`), so
/// requests in progress can finish before the process exits.
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::warn!(%error, "cannot listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    // Windows has no SIGTERM; Ctrl+C is enough there.
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    // `select!` waits for whichever finishes first.
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}
