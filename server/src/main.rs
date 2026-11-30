//! `cargo run -p server`: starts the web server.
//! `cargo run -p server -- create-admin <email>`: makes the first admin,
//! reading the password from standard input.
//! Configuration comes from environment variables; see src/config.rs.

use std::io::BufRead;
use std::net::SocketAddr;

use anyhow::{Context, Result, bail};
use server::app::{AppState, router};
use server::auth::{check_password_rules, hash_password};
use server::config::Config;
use server::db::Db;
use server::editors::{self, Role, looks_like_email, normalize_email};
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => {}
        [command, email] if command == "create-admin" => return create_admin(&config, email).await,
        _ => {
            bail!("usage: server            (start the server)\n       server create-admin <email>")
        }
    }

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
    if !config.secure_cookies {
        tracing::warn!(
            "WEBPRESENT_SECURE_COOKIES is false: session cookies may travel over plain http"
        );
    }
    // Make the stand-in hash now, so the first login with an unknown email
    // takes no longer than any other (otherwise its timing would differ).
    server::auth::dummy_hash();
    let app = router(AppState::new(db, config.secure_cookies), &config.static_dir);

    let listener = tokio::net::TcpListener::bind(config.addr)
        .await
        .with_context(|| format!("could not listen on {}", config.addr))?;
    tracing::info!(addr = %config.addr, db = %config.db_path.display(), "server started");

    // `with_connect_info` gives handlers the client's address (for rate limits).
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .context("server stopped with an error")?;
    tracing::info!("server stopped");
    Ok(())
}

/// Creates the first admin (or another one) directly in the database.
/// The password is read from standard input, so it does not end up in the
/// shell history: `server create-admin a@example.org`, then type it and
/// press Enter, or pipe it in from a password manager.
async fn create_admin(config: &Config, email: &str) -> Result<()> {
    let email = normalize_email(email);
    if !looks_like_email(&email) {
        bail!("{email:?} does not look like an email address");
    }
    eprintln!("Password for {email} (at least 10 characters), then Enter:");
    let mut password = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut password)
        .context("could not read the password")?;
    let password = password.trim_end_matches(['\r', '\n']).to_string();
    check_password_rules(&password).map_err(|e| anyhow::anyhow!("{e}"))?;

    let db = Db::open(&config.db_path).with_context(|| {
        format!(
            "could not open the database at {}",
            config.db_path.display()
        )
    })?;
    let hash = hash_password(&password);
    let lookup = email.clone();
    let created = db
        .call(move |c| {
            if editors::active_email_exists(c, &lookup)? {
                return Ok(None);
            }
            editors::create_editor(c, &lookup, &hash, Role::Admin, true).map(Some)
        })
        .await?;
    match created {
        Some(editor) => {
            println!(
                "Admin {} created (id {}). Log in with this email and password.",
                editor.email, editor.id
            );
            Ok(())
        }
        None => bail!("an active editor with {email} already exists"),
    }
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
