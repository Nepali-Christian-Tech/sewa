//! The HTTP routes. One router serves the API under `/api` and the built
//! app (`app/dist`) for every other path.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::header::{CACHE_CONTROL, HeaderValue, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Json, Response};
use axum::routing::{delete, get, post, put};
use serde_json::json;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

use crate::api;
use crate::api_songs;
use crate::backup;
use crate::db::{Db, schema_version};
use crate::limit::Limiter;
use crate::lists;
use crate::relay::{self, Relay};
use crate::reports;
use crate::review;

/// Largest request body accepted (docs/DATA_SHAPES.md section 8: limits).
/// Big enough for a song, or an import batch of 50 (app/src/lib/api/client.ts).
pub const MAX_BODY_BYTES: usize = 1024 * 1024;
/// For every route that does not carry songs.
pub const SMALL_BODY_BYTES: usize = 16 * 1024;
/// For a shared service list.
pub const LIST_BODY_BYTES: usize = 64 * 1024;

/// What every handler can reach. `Clone` is cheap: every field is a
/// shared handle (`Arc`), not a copy.
#[derive(Clone)]
pub struct AppState {
    pub db: Db,
    /// Failed logins, by email.
    pub limiter: Arc<Limiter>,
    /// Failed logins and invite attempts, by client address.
    pub ip_limiter: Arc<Limiter>,
    /// Reports and missing-song requests, by kind and client address.
    pub public_limiter: Arc<Limiter>,
    pub secure_cookies: bool,
    /// Where publishing writes the song library files (served as /songs/).
    pub library_dir: PathBuf,
    /// One publish at a time, so two rebuilds never write the files together.
    pub publish_lock: Arc<tokio::sync::Mutex<()>>,
    /// Where the daily backups go (None: off), for the health check.
    pub backup_dir: Option<PathBuf>,
    /// Live rooms (task 1c-02), in memory.
    pub relay: Arc<Relay>,
}

impl AppState {
    pub fn new(db: Db, secure_cookies: bool, library_dir: PathBuf) -> Self {
        AppState {
            db,
            limiter: Arc::new(Limiter::new(LOGIN_FAILURES, LOGIN_WINDOW)),
            ip_limiter: Arc::new(Limiter::new(IP_FAILURES, LOGIN_WINDOW)),
            public_limiter: Arc::new(Limiter::new(PUBLIC_SENDS, PUBLIC_WINDOW)),
            secure_cookies,
            library_dir,
            publish_lock: Arc::new(tokio::sync::Mutex::new(())),
            backup_dir: None,
            relay: Arc::new(Relay::new(DEFAULT_MAX_ROOMS)),
        }
    }
}

/// At most this many failed logins per email, and four times as many per
/// address (a church shares one address), in `LOGIN_WINDOW`.
pub const LOGIN_FAILURES: usize = 5;
pub const IP_FAILURES: usize = LOGIN_FAILURES * 4;
pub const LOGIN_WINDOW: Duration = Duration::from_secs(15 * 60);

/// Reports and missing-song requests: this many of each per address per
/// hour. A whole church may share one address, so not too few.
pub const PUBLIC_SENDS: usize = 20;
pub const PUBLIC_WINDOW: Duration = Duration::from_secs(60 * 60);

/// Live rooms open at once on the whole server, unless WEBPRESENT_MAX_ROOMS
/// says otherwise. From the load check (task 1c-06, docs/TASKS.md): 300
/// rooms of 20 screens (6,300 connections) used 77 MB and a third of one
/// CPU core, with slides arriving in about a millisecond. Run
/// tools/relay-load on the real server and adjust.
pub const DEFAULT_MAX_ROOMS: usize = 300;

/// Builds the whole router: API, static app, and the layers around them.
pub fn router(state: AppState, static_dir: &Path) -> Router {
    // Routes that only ever receive a little JSON (a login, a note, a
    // version number): 16 KB is plenty, and a bigger body is refused
    // before it is read (task 1b-11).
    let small = Router::new()
        .route("/health", get(health))
        .route("/login", post(api::login))
        .route("/logout", post(api::logout))
        .route("/me", get(api::me))
        .route("/invites/accept", post(api::accept_invite))
        .route("/admin/editors", get(api::list_editors))
        .route("/admin/editors/invite", post(api::invite_editor))
        .route("/admin/editors/{id}", delete(api::remove_editor))
        .route("/admin/editors/{id}/trust", put(review::set_trust))
        .route("/songs/{id}/publish", post(api_songs::publish))
        .route("/songs/{id}/submit", post(review::submit))
        .route("/songs/{id}/versions", get(api_songs::versions))
        .route("/songs/{id}/versions/{version}", get(api_songs::version))
        .route("/songs/{id}/restore/{version}", post(api_songs::restore))
        .route("/admin/pending", get(review::list_pending))
        .route("/admin/pending/{id}/approve", post(review::approve))
        .route("/admin/pending/{id}/reject", post(review::reject))
        .route("/reports", post(reports::send_report))
        .route("/missing", post(reports::send_missing))
        .route("/admin/reports", get(reports::list_reports))
        .route("/admin/reports/{id}/resolve", post(reports::resolve_report))
        .route("/admin/missing", get(reports::list_missing))
        .route("/admin/missing/dismiss", post(reports::dismiss_missing))
        .route("/rooms", post(relay::create_room))
        .route("/rooms/end", post(relay::end_room))
        .route("/rooms/exists/{key}", get(relay::exists))
        // `route_layer` applies to the routes above it in this router only.
        .route_layer(RequestBodyLimitLayer::new(SMALL_BODY_BYTES));

    // Shared lists (task 1c-01): up to 200 items of titles and ids.
    let shared = Router::new()
        .route("/lists", post(lists::create))
        .route("/lists/{id}", get(lists::get))
        .route_layer(RequestBodyLimitLayer::new(LIST_BODY_BYTES));

    // Routes that carry whole songs: up to MAX_BODY_BYTES (the outer limit).
    let songs = Router::new()
        .route("/songs", get(api_songs::list).post(api_songs::create))
        .route("/songs/import", post(api_songs::import))
        .route("/songs/details", post(api_songs::set_details))
        .route("/songs/{id}", get(api_songs::get).put(api_songs::update));

    let api = small
        .merge(shared)
        .merge(songs)
        // Unknown API paths answer in JSON, not with the app's 404 page.
        .fallback(api_not_found);

    // `precompressed_br` sends `file.js.br` (made at build time) to browsers
    // that accept Brotli, instead of compressing on every request.
    let files = ServeDir::new(static_dir).precompressed_br();

    Router::new()
        .nest("/api", api)
        // The live relay's WebSocket (task 1c-02).
        .route("/ws/session/{key}", get(relay::connect))
        .fallback_service(files)
        .layer(middleware::from_fn(headers))
        .layer(RequestBodyLimitLayer::new(MAX_BODY_BYTES))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

/// `GET /api/health`: for the uptime alert (1b-11) and for checking a deploy.
/// 200 when the database answers, 503 when it does not.
async fn health(State(state): State<AppState>) -> Response {
    let db = state
        .db
        .call(|conn| conn.query_row("SELECT 1", [], |row| row.get::<_, i64>(0)))
        .await;
    // `match` takes the result apart once: the Ok and Err arms each get
    // what they need, with no second check of which one it was.
    let (status, ok) = match db {
        Ok(_) => (StatusCode::OK, true),
        Err(error) => {
            tracing::error!(%error, "health check: database unavailable");
            (StatusCode::SERVICE_UNAVAILABLE, false)
        }
    };
    // Backups (task 1b-11): "ok", "stale" (none in two days: the uptime
    // check stops its heartbeat, which raises the alert), or "off".
    let (backup, hours) = match &state.backup_dir {
        None => ("off", None),
        Some(dir) => match backup::newest_age(dir) {
            Some(age) if age < backup::STALE_AFTER => ("ok", Some(age.as_secs() / 3600)),
            Some(age) => ("stale", Some(age.as_secs() / 3600)),
            None => ("stale", None),
        },
    };
    let body = json!({
        "status": if ok { "ok" } else { "error" },
        "version": env!("CARGO_PKG_VERSION"),
        "database": if ok { "ok" } else { "unavailable" },
        "schemaVersion": schema_version(),
        "backup": backup,
        "lastBackupHoursAgo": hours,
        "relay": state.relay.counts(),
    });
    (status, Json(body)).into_response()
}

async fn api_not_found() -> Response {
    (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" }))).into_response()
}

/// How long browsers and Cloudflare may keep each kind of file.
///
/// - `assets/` files have a content hash in their name and never change:
///   keep them a year.
/// - Pages, the service worker, and the song and Bible manifests must be
///   checked every time, or updates would not be noticed (`no-cache` means
///   "ask the server first", not "do not store").
/// - Everything else (song library, Bible books, icons): an hour.
pub fn cache_control(path: &str) -> &'static str {
    let file = path.rsplit('/').next().unwrap_or("");
    if path.starts_with("/api/") {
        "no-store"
    } else if path.starts_with("/assets/") {
        "public, max-age=31536000, immutable"
    } else if path == "/"
        || file.ends_with(".html")
        || file == "sw.js"
        || file == "manifest.json"
        || file == "manifest.webmanifest"
    {
        "no-cache"
    } else {
        "public, max-age=3600"
    }
}

/// Adds cache and safety headers to every response.
async fn headers(request: Request, next: Next) -> Response {
    let path = request.uri().path().to_string();
    let mut response = next.run(request).await;
    let h = response.headers_mut();
    if !h.contains_key(CACHE_CONTROL) {
        h.insert(
            CACHE_CONTROL,
            HeaderValue::from_static(cache_control(&path)),
        );
    }
    // The browser must not guess file types, and other sites need not see our paths.
    h.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(REFERRER_POLICY, HeaderValue::from_static("same-origin"));
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use http_body_util::BodyExt;
    // `oneshot` sends one request straight into the router, no network needed.
    use tower::ServiceExt;

    static NEXT_DIR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    /// A router over an in-memory database and a tiny static folder.
    fn test_app() -> (Router, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "webpresent-static-{}-{}",
            std::process::id(),
            // Tests run in parallel; a counter gives each its own folder
            // (the clock alone can give two tests the same name on Windows).
            NEXT_DIR.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir_all(dir.join("assets")).unwrap();
        std::fs::write(dir.join("index.html"), "<!doctype html><title>t</title>").unwrap();
        std::fs::write(dir.join("assets/main-abc123.js"), "console.log(1)").unwrap();
        std::fs::write(dir.join("assets/main-abc123.js.br"), "BROTLI").unwrap();
        let state = AppState::new(Db::open_in_memory().unwrap(), true, dir.join("songs"));
        (router(state, &dir), dir)
    }

    async fn get(app: Router, uri: &str, accept_br: bool) -> Response {
        let mut request = Request::builder().uri(uri);
        if accept_br {
            request = request.header("accept-encoding", "br");
        }
        app.oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    async fn body_text(response: Response) -> String {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[tokio::test]
    async fn health_reports_ok() {
        let (app, dir) = test_app();
        let response = get(app, "/api/health", false).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[CACHE_CONTROL], "no-store");
        let body: serde_json::Value = serde_json::from_str(&body_text(response).await).unwrap();
        assert_eq!(body["status"], "ok");
        assert_eq!(body["database"], "ok");
        assert_eq!(body["schemaVersion"], schema_version());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn unknown_api_path_is_json_404() {
        let (app, dir) = test_app();
        let response = get(app, "/api/nothing", false).await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(body_text(response).await, r#"{"error":"not found"}"#);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn serves_the_app_with_cache_headers() {
        let (app, dir) = test_app();
        let page = get(app.clone(), "/", false).await;
        assert_eq!(page.status(), StatusCode::OK);
        assert_eq!(page.headers()[CACHE_CONTROL], "no-cache");
        assert_eq!(page.headers()[X_CONTENT_TYPE_OPTIONS], "nosniff");
        assert!(body_text(page).await.contains("<title>t</title>"));

        let asset = get(app.clone(), "/assets/main-abc123.js", false).await;
        assert_eq!(
            asset.headers()[CACHE_CONTROL],
            "public, max-age=31536000, immutable"
        );
        assert_eq!(body_text(asset).await, "console.log(1)");

        assert_eq!(
            get(app, "/missing.txt", false).await.status(),
            StatusCode::NOT_FOUND
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn sends_the_brotli_copy_when_accepted() {
        let (app, dir) = test_app();
        let response = get(app, "/assets/main-abc123.js", true).await;
        assert_eq!(response.headers()["content-encoding"], "br");
        assert_eq!(body_text(response).await, "BROTLI");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn refuses_a_body_over_the_limit() {
        let (app, dir) = test_app();
        let big = vec![b'x'; MAX_BODY_BYTES + 1];
        let request = Request::builder()
            .method("POST")
            .uri("/api/health")
            .header("content-length", big.len())
            .body(Body::from(big))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);

        // Small routes refuse much less; song routes take more.
        let send = |uri: &'static str, size: usize| {
            let body = format!("{{\"email\":\"{}\"}}", "x".repeat(size));
            Request::builder()
                .method("POST")
                .uri(uri)
                .header("content-type", "application/json")
                .header("content-length", body.len())
                .body(Body::from(body))
                .unwrap()
        };
        let login = app
            .clone()
            .oneshot(send("/api/login", SMALL_BODY_BYTES))
            .await
            .unwrap();
        assert_eq!(login.status(), StatusCode::PAYLOAD_TOO_LARGE);
        let song = app
            .oneshot(send("/api/songs", SMALL_BODY_BYTES * 4))
            .await
            .unwrap();
        assert_eq!(
            song.status(),
            StatusCode::UNAUTHORIZED,
            "read, then refused for no login"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    async fn health_reports_the_backups() {
        let (app, dir) = test_app();
        let response = get(app, "/api/health", false).await;
        let body: serde_json::Value = serde_json::from_str(&body_text(response).await).unwrap();
        // test_app has backups off.
        assert_eq!(body["backup"], "off");
        assert_eq!(body["status"], "ok");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn cache_rules() {
        assert_eq!(cache_control("/"), "no-cache");
        assert_eq!(cache_control("/output.html"), "no-cache");
        assert_eq!(cache_control("/sw.js"), "no-cache");
        assert_eq!(cache_control("/songs/manifest.json"), "no-cache");
        assert_eq!(cache_control("/bible/sample/manifest.json"), "no-cache");
        assert_eq!(cache_control("/songs/all.json"), "public, max-age=3600");
        assert_eq!(
            cache_control("/bible/sample/JHN.json"),
            "public, max-age=3600"
        );
        assert_eq!(
            cache_control("/assets/main-abc.js"),
            "public, max-age=31536000, immutable"
        );
        assert_eq!(cache_control("/api/health"), "no-store");
    }
}
