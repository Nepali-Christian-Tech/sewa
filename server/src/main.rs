//! `cargo run -p server`: starts the web server.
//! `cargo run -p server -- create-admin <email>`: makes the first admin,
//! reading the password from standard input.
//! `cargo run -p server -- backup`: one database backup now (task 1b-11).
//! Configuration comes from environment variables; see src/config.rs.

use std::io::BufRead;
use std::net::SocketAddr;

use anyhow::{Context, Result, bail};
use server::app::{AppState, router};
use server::auth::{check_password_rules, hash_password};
use server::config::Config;
use server::db::Db;
use server::editors::{self, Role, looks_like_email, normalize_email};
use server::{api_songs, songstore};
use songs::{AllSongs, LibraryManifest, Mode};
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
        [command, file] if command == "import-library" => {
            return import_library(&config, file).await;
        }
        [command] if command == "backup" => return backup_now(&config).await,
        _ => bail!(
            "usage: server                          (start the server)\n       \
             server create-admin <email>\n       \
             server import-library <songs/all.json>\n       \
             server backup                   (one database backup now)"
        ),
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
    let mut state = AppState::new(db, config.secure_cookies, config.library_dir.clone());
    state.backup_dir = config.backup_dir.clone();
    match &config.backup_dir {
        // `tokio::spawn` runs the loop alongside the server, on its own.
        Some(dir) => {
            tracing::info!(dir = %dir.display(), keep = config.backup_keep, "daily database backups on");
            tokio::spawn(server::backup::keep_backing_up(
                state.db.clone(),
                dir.clone(),
                config.backup_keep,
            ));
        }
        None => tracing::warn!("WEBPRESENT_BACKUP_DIR is off: no database backups"),
    }
    state.relay = std::sync::Arc::new(
        server::relay::Relay::with_limits(config.max_rooms, config.rooms_per_address)
            .with_max_followers(config.max_followers),
    );
    tokio::spawn(server::relay::keep_sweeping(state.relay.clone()));
    tokio::spawn(server::lists::keep_expiring(
        state.db.clone(),
        config.list_expiry_days,
    ));

    // If songs have been published, write the library files from the
    // database now, so they can never lag behind it (for example after a
    // failed write, or a new deploy that brought the build's sample files).
    // With no published songs yet, the files on disk are left alone.
    let published = state
        .db
        .call(|c| songstore::published_songs(c).map(|s| s.len()))
        .await?;
    if published > 0 {
        api_songs::rebuild_library(&state)
            .await
            .map_err(|e| anyhow::anyhow!("could not write the song library: {e}"))?;
    }

    let mut app = router(state, &config.static_dir);
    if config.trust_private_proxy {
        // An extension is a typed value attached to every request; client_ip looks for it.
        app = app.layer(axum::Extension(server::auth::TrustPrivateProxy));
        tracing::info!("believing X-Forwarded-For from private network peers");
    }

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
/// `server backup`: one backup now (for example before an upgrade), into
/// the same folder the daily backups use, then the same pruning.
async fn backup_now(config: &Config) -> Result<()> {
    let Some(dir) = &config.backup_dir else {
        bail!("WEBPRESENT_BACKUP_DIR is off; set it to a folder to make a backup");
    };
    let db = Db::open(&config.db_path).with_context(|| {
        format!(
            "could not open the database at {}",
            config.db_path.display()
        )
    })?;
    let path = server::backup::run(&db, dir, config.backup_keep).await?;
    println!("Backup written to {}", path.display());
    Ok(())
}

/// One-time move of an existing library (made by tools/song-import) into
/// the database, so publishing a song does not drop the others. Every song
/// is checked with the same rules as a publish. The library version
/// continues from the existing manifest, so apps see the next one as new.
async fn import_library(config: &Config, all_json: &str) -> Result<()> {
    let path = std::path::Path::new(all_json);
    let all: AllSongs = serde_json::from_str(
        &std::fs::read_to_string(path).with_context(|| format!("could not read {all_json}"))?,
    )
    .with_context(|| format!("{all_json} is not a song library (all.json)"))?;
    let manifest_version = path
        .with_file_name("manifest.json")
        .canonicalize()
        .ok()
        .and_then(|m| std::fs::read_to_string(m).ok())
        .and_then(|text| serde_json::from_str::<LibraryManifest>(&text).ok())
        .map_or(0, |m| m.version);

    let mut checked = Vec::with_capacity(all.songs.len());
    for song in all.songs {
        let song = songs::normalize(song);
        songs::validate(&song, Mode::Publish).with_context(|| format!("song {}", song.id))?;
        checked.push(song);
    }
    let total = checked.len();
    let db = Db::open(&config.db_path).with_context(|| {
        format!(
            "could not open the database at {}",
            config.db_path.display()
        )
    })?;
    let added = db
        .call(move |c| songstore::import_published(c, checked, manifest_version))
        .await?;
    println!(
        "Imported {added} of {total} songs as published ({} were already there). \
         The server writes the library files from the database when it starts.",
        total - added
    );
    Ok(())
}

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
