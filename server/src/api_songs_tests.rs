//! Tests for the song routes (api_songs.rs), through the whole router.

use axum::Router;
use axum::body::Body;
use axum::http::header::{CONTENT_TYPE, COOKIE};
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::app::{AppState, router};
use crate::auth::{hash_password, new_token, token_hash};
use crate::db::Db;
use crate::editors::{self, Role};

struct Setup {
    app: Router,
    trusted: String,
    untrusted: String,
    library: std::path::PathBuf,
}

/// A router, a trusted and an untrusted editor (session tokens), and a
/// library folder of its own.
async fn setup(name: &str) -> Setup {
    let db = Db::open_in_memory().unwrap();
    let library =
        std::env::temp_dir().join(format!("webpresent-songs-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&library);
    let (trusted, untrusted) = (new_token(), new_token());
    let (t, u) = (token_hash(&trusted), token_hash(&untrusted));
    let hash = hash_password("not used in these tests");
    db.call(move |c| {
        let a = editors::create_editor(c, "admin@example.org", &hash, Role::Admin, true)?;
        let e = editors::create_editor(c, "new@example.org", &hash, Role::Editor, false)?;
        editors::create_session(c, a.id, &t, 30)?;
        editors::create_session(c, e.id, &u, 30)
    })
    .await
    .unwrap();
    let app = router(
        AppState::new(db, true, library.clone()),
        std::path::Path::new("no-static-files"),
    );
    Setup {
        app,
        trusted,
        untrusted,
        library,
    }
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(COOKIE, format!("session={token}"))
        .header(CONTENT_TYPE, "application/json")
        .body(body.map_or(Body::empty(), |b| Body::from(b.to_string())))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

// Invented text only (CLAUDE.md hard rule 10).
fn draft() -> Value {
    json!({ "title": "नमूना गीत", "lyrics": "पद १\nनमूना पङ्क्ति\n\nकोरस\nकोरसको पङ्क्ति" })
}

#[tokio::test]
async fn create_save_and_conflict() {
    let s = setup("conflict").await;
    let (status, created) = call(
        &s.app,
        "POST",
        "/api/songs",
        &s.trusted,
        Some(json!({ "song": draft() })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["song"]["id"], "s_namuna-git");
    assert_eq!(created["song"]["titleRoman"], "Namuna git");
    assert_eq!(created["version"], 1);
    assert_eq!(created["status"], "draft");
    assert_eq!(created["updatedBy"], "admin@example.org");

    let (status, _) = call(
        &s.app,
        "POST",
        "/api/songs",
        &s.trusted,
        Some(json!({ "song": draft() })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "same id again");

    let mut edit = draft();
    edit["copyright"] = json!("[COPYRIGHT]");
    let body = json!({ "song": edit, "baseVersion": 1 });
    let (status, saved) = call(
        &s.app,
        "PUT",
        "/api/songs/s_namuna-git",
        &s.untrusted,
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "any editor may save");
    assert_eq!(saved["version"], 2);

    // Someone still looking at version 1 tries to save: refused, with version 2 attached.
    let body = json!({ "song": draft(), "baseVersion": 1 });
    let (status, conflict) = call(
        &s.app,
        "PUT",
        "/api/songs/s_namuna-git",
        &s.trusted,
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(conflict["error"], "version_conflict");
    assert_eq!(conflict["current"]["version"], 2);
    assert_eq!(conflict["current"]["song"]["copyright"], "[COPYRIGHT]");

    let (_, list) = call(&s.app, "GET", "/api/songs", &s.trusted, None).await;
    assert_eq!(list[0]["id"], "s_namuna-git");
    // The list shows the romanized title and who saved last (task 1d-07).
    assert_eq!(list[0]["titleRoman"], "Namuna git");
    assert_eq!(list[0]["updatedBy"], "new@example.org");
    let (status, _) = call(&s.app, "GET", "/api/songs/s_nothing", &s.trusted, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = call(&s.app, "GET", "/api/songs", "not-a-session", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn bad_songs_are_refused_with_the_field() {
    let s = setup("invalid").await;
    // Preeti-encoded text looks like Latin letters.
    let preeti = json!({ "song": { "title": "t", "lyrics": "k|e d]/f]" } });
    let (status, body) = call(&s.app, "POST", "/api/songs", &s.trusted, Some(preeti)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "invalid");
    assert_eq!(body["field"], "lyrics");
    let no_title = json!({ "song": { "lyrics": "नमूना" } });
    let (_, body) = call(&s.app, "POST", "/api/songs", &s.trusted, Some(no_title)).await;
    assert_eq!(body["field"], "title");
}

#[tokio::test]
async fn publish_writes_the_library_and_needs_trust() {
    let s = setup("publish").await;
    let read = |name: &str| -> Value {
        serde_json::from_slice(&std::fs::read(s.library.join(name)).unwrap()).unwrap()
    };
    call(
        &s.app,
        "POST",
        "/api/songs",
        &s.trusted,
        Some(json!({ "song": draft() })),
    )
    .await;

    // A draft without copyright and license cannot go public.
    let publish = |v: u64| Some(json!({ "version": v }));
    let (status, body) = call(
        &s.app,
        "POST",
        "/api/songs/s_namuna-git/publish",
        &s.trusted,
        publish(1),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["field"], "copyright");

    let mut done = draft();
    done["copyright"] = json!("[COPYRIGHT]");
    done["license"] = json!("permission");
    let body = json!({ "song": done, "baseVersion": 1 });
    call(
        &s.app,
        "PUT",
        "/api/songs/s_namuna-git",
        &s.trusted,
        Some(body),
    )
    .await;

    // New editors cannot publish yet (approval arrives in 1b-10).
    let (status, body) = call(
        &s.app,
        "POST",
        "/api/songs/s_namuna-git/publish",
        &s.untrusted,
        publish(2),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "needs_approval");
    // Publishing a version you have not seen is refused.
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/songs/s_namuna-git/publish",
        &s.trusted,
        publish(1),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, body) = call(
        &s.app,
        "POST",
        "/api/songs/s_namuna-git/publish",
        &s.trusted,
        publish(2),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "published");
    assert_eq!(read("manifest.json")["version"], 1);
    assert_eq!(read("manifest.json")["count"], 1);
    assert_eq!(read("all.json")["songs"][0]["version"], 2);
    assert_eq!(read("index.json")[0]["f"], "नमूना पङ्क्ति");

    // Restore version 1: a new draft version; the library keeps version 2 until published.
    let (status, body) = call(
        &s.app,
        "POST",
        "/api/songs/s_namuna-git/restore/1",
        &s.trusted,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["version"], 3);
    assert_eq!(body["status"], "changed");
    assert_eq!(read("all.json")["songs"][0]["version"], 2);

    let (_, history) = call(
        &s.app,
        "GET",
        "/api/songs/s_namuna-git/versions",
        &s.trusted,
        None,
    )
    .await;
    let versions: Vec<u64> = history
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["version"].as_u64().unwrap())
        .collect();
    assert_eq!(versions, [3, 2, 1]);
    let (_, old) = call(
        &s.app,
        "GET",
        "/api/songs/s_namuna-git/versions/1",
        &s.trusted,
        None,
    )
    .await;
    assert_eq!(old["copyright"], "");

    // Version 3 is version 1's text, which has no copyright: refused, library unchanged.
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/songs/s_namuna-git/publish",
        &s.trusted,
        publish(3),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(read("manifest.json")["version"], 1);
    std::fs::remove_dir_all(&s.library).unwrap();
}

#[tokio::test]
async fn import_creates_drafts_and_never_overwrites() {
    let s = setup("import").await;
    // An existing song with the id the first import would get.
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/songs",
        &s.untrusted,
        Some(json!({ "song": draft() })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let songs = json!({ "songs": [
        draft(),
        { "title": "t", "lyrics": "k|e d]/f]" },
        { "id": "s_ignored", "title": "नमूना गीत", "lyrics": "नमूना" },
    ]});
    let (status, body) = call(
        &s.app,
        "POST",
        "/api/songs/import",
        &s.untrusted,
        Some(songs),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let ids: Vec<&str> = body["created"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, vec!["s_namuna-git-2", "s_namuna-git-3"]);
    assert_eq!(body["created"][1]["index"], 2);
    assert_eq!(
        body["failed"],
        json!([{ "index": 1, "error": "invalid", "field": "lyrics" }])
    );

    // The first song is untouched; the new ones are drafts at version 1.
    let (_, first) = call(&s.app, "GET", "/api/songs/s_namuna-git", &s.trusted, None).await;
    assert_eq!(first["version"], 1);
    let (_, made) = call(&s.app, "GET", "/api/songs/s_namuna-git-2", &s.trusted, None).await;
    assert_eq!(made["status"], "draft");
    assert_eq!(made["updatedBy"], "new@example.org");

    // Empty, too many, and not logged in are refused.
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/songs/import",
        &s.trusted,
        Some(json!({ "songs": [] })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let many: Vec<Value> = (0..101).map(|_| draft()).collect();
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/songs/import",
        &s.trusted,
        Some(json!({ "songs": many })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/songs/import",
        "nobody",
        Some(json!({ "songs": [draft()] })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// A published song `s_namuna-git` (version 1), made by the trusted admin.
async fn published(s: &Setup) {
    let mut song = draft();
    song["copyright"] = json!("[COPYRIGHT]");
    song["license"] = json!("permission");
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/songs",
        &s.trusted,
        Some(json!({ "song": song })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/songs/s_namuna-git/publish",
        &s.trusted,
        Some(json!({ "version": 1 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn reports_for_public_songs_only_and_admins_handle_them() {
    let s = setup("reports").await;
    published(&s).await;
    call(
        &s.app,
        "POST",
        "/api/songs",
        &s.trusted,
        Some(json!({ "song": { "title": "Draft only", "lang": "en" } })),
    )
    .await;

    let report =
        |id: &str, note: &str| Some(json!({ "songId": id, "songVersion": 1, "note": note }));
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/reports",
        "",
        report("s_namuna-git", " Line 2 is spelled wrong "),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/reports",
        "",
        report("s_draft-only", "x"),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "drafts are not public");
    let (status, _) = call(&s.app, "POST", "/api/reports", "", report("s_nothing", "x")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/reports",
        "",
        report("s_namuna-git", "   "),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Only admins read them.
    let (status, _) = call(&s.app, "GET", "/api/admin/reports", &s.untrusted, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = call(&s.app, "GET", "/api/admin/reports", "", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (_, list) = call(&s.app, "GET", "/api/admin/reports", &s.trusted, None).await;
    assert_eq!(list[0]["songTitle"], "नमूना गीत");
    assert_eq!(list[0]["note"], "Line 2 is spelled wrong");
    assert_eq!(list[0]["resolvedAt"], Value::Null);

    let id = list[0]["id"].as_i64().unwrap();
    let (status, _) = call(
        &s.app,
        "POST",
        &format!("/api/admin/reports/{id}/resolve"),
        &s.trusted,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, list) = call(&s.app, "GET", "/api/admin/reports", &s.trusted, None).await;
    assert!(list[0]["resolvedAt"].is_string());
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/admin/reports/999/resolve",
        &s.trusted,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn missing_songs_are_counted_dismissed_and_rate_limited() {
    let s = setup("missing").await;
    let missing = |q: &str| Some(json!({ "query": q }));
    for query in ["  Sample  Song ", "sample song", "नमूना"] {
        let (status, _) = call(&s.app, "POST", "/api/missing", "", missing(query)).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
    let (status, _) = call(&s.app, "POST", "/api/missing", "", missing(" ")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (_, list) = call(&s.app, "GET", "/api/admin/missing", &s.trusted, None).await;
    assert_eq!(list[0]["query"], "sample song");
    assert_eq!(list[0]["count"], 2);
    assert_eq!(list.as_array().unwrap().len(), 2);

    let (status, _) = call(
        &s.app,
        "POST",
        "/api/admin/missing/dismiss",
        &s.trusted,
        missing("sample song"),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, list) = call(&s.app, "GET", "/api/admin/missing", &s.trusted, None).await;
    assert_eq!(list.as_array().unwrap().len(), 1);

    // Asked for again: back, with its count kept. Then the hourly limit.
    let mut last = StatusCode::OK;
    for _ in 0..30 {
        last = call(&s.app, "POST", "/api/missing", "", missing("sample song"))
            .await
            .0;
    }
    assert_eq!(last, StatusCode::TOO_MANY_REQUESTS);
    let (_, list) = call(&s.app, "GET", "/api/admin/missing", &s.trusted, None).await;
    assert_eq!(list[0]["query"], "sample song");
    assert_eq!(list[0]["count"], 2 + 20 - 3);
}

/// A finished song (copyright and license) saved by the untrusted editor.
async fn untrusted_song(s: &Setup) {
    let mut song = draft();
    song["copyright"] = json!("[COPYRIGHT]");
    song["license"] = json!("permission");
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/songs",
        &s.untrusted,
        Some(json!({ "song": song })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn new_editors_submit_and_admins_approve() {
    let s = setup("approve").await;
    untrusted_song(&s).await;
    let v = |n: u64| Some(json!({ "version": n }));

    // Publishing is refused; submitting works and shows on the song and the list.
    let (status, body) = call(
        &s.app,
        "POST",
        "/api/songs/s_namuna-git/publish",
        &s.untrusted,
        v(1),
    )
    .await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::FORBIDDEN, Some("needs_approval"))
    );
    let (status, record) = call(
        &s.app,
        "POST",
        "/api/songs/s_namuna-git/submit",
        &s.untrusted,
        v(1),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(record["review"]["state"], "pending");
    assert_eq!(record["review"]["submittedBy"], "new@example.org");
    let (_, list) = call(&s.app, "GET", "/api/songs", &s.untrusted, None).await;
    assert_eq!(list[0]["pending"], true);

    // Only admins see and decide.
    let (status, _) = call(&s.app, "GET", "/api/admin/pending", &s.untrusted, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (_, pending) = call(&s.app, "GET", "/api/admin/pending", &s.trusted, None).await;
    assert_eq!(pending[0]["title"], "नमूना गीत");
    assert_eq!(pending[0]["version"], 1);
    let id = pending[0]["id"].as_i64().unwrap();

    // The editor saves again meanwhile: approval still publishes version 1.
    let mut changed = draft();
    changed["title"] = json!("नमूना गीत नयाँ");
    changed["copyright"] = json!("[COPYRIGHT]");
    changed["license"] = json!("permission");
    call(
        &s.app,
        "PUT",
        "/api/songs/s_namuna-git",
        &s.untrusted,
        Some(json!({ "song": changed, "baseVersion": 1 })),
    )
    .await;
    let (status, _) = call(
        &s.app,
        "POST",
        &format!("/api/admin/pending/{id}/approve"),
        &s.trusted,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, record) = call(&s.app, "GET", "/api/songs/s_namuna-git", &s.trusted, None).await;
    assert_eq!(record["publishedVersion"], 1);
    assert_eq!(record["status"], "changed");
    assert_eq!(record["review"]["state"], "approved");
    let library: Value =
        serde_json::from_slice(&std::fs::read(s.library.join("all.json")).unwrap()).unwrap();
    assert_eq!(library["songs"][0]["title"], "नमूना गीत");
    let (status, _) = call(
        &s.app,
        "POST",
        &format!("/api/admin/pending/{id}/approve"),
        &s.trusted,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "already decided");
}

#[tokio::test]
async fn rejecting_replacing_and_trust() {
    let s = setup("reject").await;
    untrusted_song(&s).await;
    let v = |n: u64| Some(json!({ "version": n }));

    // A draft that cannot be published cannot be submitted either.
    call(
        &s.app,
        "POST",
        "/api/songs",
        &s.untrusted,
        Some(json!({ "song": { "title": "Unfinished", "lang": "en" } })),
    )
    .await;
    let (status, body) = call(
        &s.app,
        "POST",
        "/api/songs/s_unfinished/submit",
        &s.untrusted,
        v(1),
    )
    .await;
    assert_eq!(
        (status, body["error"].as_str()),
        (StatusCode::BAD_REQUEST, Some("invalid"))
    );

    // Submitting twice keeps one open request.
    call(
        &s.app,
        "POST",
        "/api/songs/s_namuna-git/submit",
        &s.untrusted,
        v(1),
    )
    .await;
    call(
        &s.app,
        "POST",
        "/api/songs/s_namuna-git/submit",
        &s.untrusted,
        v(1),
    )
    .await;
    let (_, pending) = call(&s.app, "GET", "/api/admin/pending", &s.trusted, None).await;
    assert_eq!(pending.as_array().unwrap().len(), 1);
    let id = pending[0]["id"].as_i64().unwrap();

    let note = Some(json!({ "note": "Please check verse 2." }));
    let (status, _) = call(
        &s.app,
        "POST",
        &format!("/api/admin/pending/{id}/reject"),
        &s.trusted,
        note,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, record) = call(&s.app, "GET", "/api/songs/s_namuna-git", &s.untrusted, None).await;
    assert_eq!(record["review"]["state"], "rejected");
    assert_eq!(record["review"]["note"], "Please check verse 2.");
    assert_eq!(record["publishedVersion"], Value::Null);

    // Trusted now: publishing works, and an open request is closed as replaced.
    call(
        &s.app,
        "POST",
        "/api/songs/s_namuna-git/submit",
        &s.untrusted,
        v(1),
    )
    .await;
    let (_, editors) = call(&s.app, "GET", "/api/admin/editors", &s.trusted, None).await;
    let new_id = editors
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["email"] == "new@example.org")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    let admin_id = editors
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["role"] == "admin")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    let trust = |t: bool| Some(json!({ "trusted": t }));
    let (status, _) = call(
        &s.app,
        "PUT",
        &format!("/api/admin/editors/{new_id}/trust"),
        &s.untrusted,
        trust(true),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = call(
        &s.app,
        "PUT",
        &format!("/api/admin/editors/{admin_id}/trust"),
        &s.trusted,
        trust(false),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = call(
        &s.app,
        "PUT",
        &format!("/api/admin/editors/{new_id}/trust"),
        &s.trusted,
        trust(true),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, me) = call(&s.app, "GET", "/api/me", &s.untrusted, None).await;
    assert_eq!(me["trusted"], true);
    let (status, record) = call(
        &s.app,
        "POST",
        "/api/songs/s_namuna-git/publish",
        &s.untrusted,
        v(1),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(record["review"]["state"], "replaced");
    let (_, pending) = call(&s.app, "GET", "/api/admin/pending", &s.trusted, None).await;
    assert_eq!(pending, json!([]));
}

// --- Shared lists (task 1c-01) ---

fn shared_list() -> Value {
    json!({
        "title": "नमूना सेवा",
        "date": "2026-12-06",
        "items": [
            { "id": "i_1", "type": "song", "songId": "s_namuna-git", "library": "public", "title": "नमूना गीत", "order": null },
            // A device song: whatever else is sent, only the title is kept.
            { "type": "song", "songId": "d_mero-git-abc123", "library": "device", "title": "मेरो गीत", "order": ["v1", "c1"],
              "lyrics": "पद १\nयो कहिल्यै सर्भरमा जानु हुँदैन" },
            { "type": "bible", "ref": { "translation": "sample", "book": "PSA", "chapter": 23, "verseStart": 1, "verseEnd": 6 } }
        ],
        "settings": { "background": { "type": "color", "value": "#16233f" }, "linesPerSlide": 2, "versesPerSlide": 1,
                      "showRoman": false, "showReference": true, "textScale": 1 }
    })
}

#[tokio::test]
async fn lists_are_shared_by_link_without_lyrics() {
    let s = setup("lists").await;
    let (status, body) = call(
        &s.app,
        "POST",
        "/api/lists",
        "",
        Some(json!({ "list": shared_list() })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = body["id"].as_str().unwrap().to_string();
    assert_eq!(id.len(), 10);

    let (status, body) = call(&s.app, "GET", &format!("/api/lists/{id}"), "", None).await;
    assert_eq!(status, StatusCode::OK);
    let list = &body["list"];
    assert_eq!(list["title"], "नमूना सेवा");
    assert_eq!(list["items"][1]["title"], "मेरो गीत");
    assert_eq!(list["items"][1]["order"], json!(["v1", "c1"]));
    assert_eq!(list["items"][2]["ref"]["book"], "PSA");
    assert!(!body.to_string().contains("सर्भरमा"), "lyrics never stored");
    assert!(list["items"][1].get("lyrics").is_none());

    let (status, _) = call(&s.app, "GET", "/api/lists/nothinghere", "", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn shared_lists_have_limits() {
    let s = setup("list-limits").await;
    let mut bad_date = shared_list();
    bad_date["date"] = json!("6 Dec");
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/lists",
        "",
        Some(json!({ "list": bad_date })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let mut many = shared_list();
    many["items"] = json!(vec![
        json!({ "type": "bible", "ref": { "translation": "sample", "book": "PSA", "chapter": 1 } });
        201
    ]);
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/lists",
        "",
        Some(json!({ "list": many })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let mut odd = shared_list();
    odd["items"][0]["library"] = json!("somewhere");
    let (status, _) = call(
        &s.app,
        "POST",
        "/api/lists",
        "",
        Some(json!({ "list": odd })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let mut last = StatusCode::OK;
    for _ in 0..21 {
        last = call(
            &s.app,
            "POST",
            "/api/lists",
            "",
            Some(json!({ "list": shared_list() })),
        )
        .await
        .0;
    }
    assert_eq!(last, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn bulk_details() {
    let s = setup("details").await;
    // One draft without a copyright, one with a copyright entered by hand.
    let mut second = json!({ "title": "दोस्रो नमूना", "lyrics": "पद १\nअर्को पङ्क्ति" });
    second["copyright"] = json!("[BY HAND]");
    for song in [draft(), second] {
        let (status, _) = call(
            &s.app,
            "POST",
            "/api/songs",
            &s.trusted,
            Some(json!({ "song": song })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }
    let (_, list) = call(&s.app, "GET", "/api/songs", &s.trusted, None).await;
    let ids: Vec<Value> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["id"].clone())
        .collect();
    let missing = list
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "s_namuna-git")
        .unwrap();
    assert_eq!(missing["hasCopyright"], false);
    assert_eq!(missing["license"], "unknown");

    let body = |dry: bool| {
        json!({
            "ids": ids,
            "change": { "copyright": "[COPYRIGHT]", "license": "public-domain" },
            "onlyMissing": true,
            "dryRun": dry,
        })
    };

    // A dry run says what would happen and saves nothing.
    let (status, preview) = call(
        &s.app,
        "POST",
        "/api/songs/details",
        &s.untrusted,
        Some(body(true)),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "any editor may change drafts");
    assert_eq!(preview["changed"][0]["id"], "s_namuna-git");
    assert_eq!(preview["changed"][0]["version"], 2);
    assert_eq!(
        preview["kept"].as_array().unwrap().len(),
        1,
        "the hand-entered copyright is kept"
    );
    let (_, record) = call(&s.app, "GET", "/api/songs/s_namuna-git", &s.trusted, None).await;
    assert_eq!(record["version"], 1, "dry run saved nothing");

    // The real change saves a new version.
    let (status, done) = call(
        &s.app,
        "POST",
        "/api/songs/details",
        &s.untrusted,
        Some(body(false)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(done["changed"].as_array().unwrap().len(), 1);
    let (_, record) = call(&s.app, "GET", "/api/songs/s_namuna-git", &s.trusted, None).await;
    assert_eq!(record["version"], 2);
    assert_eq!(record["song"]["copyright"], "[COPYRIGHT]");
    assert_eq!(record["song"]["license"], "public-domain");
    assert_eq!(record["updatedBy"], "new@example.org");

    // Again: nothing left to change.
    let (_, again) = call(
        &s.app,
        "POST",
        "/api/songs/details",
        &s.trusted,
        Some(body(false)),
    )
    .await;
    assert_eq!(again["changed"].as_array().unwrap().len(), 0);
    assert_eq!(again["kept"].as_array().unwrap().len(), 2);

    // Refused: an unknown license, a change that sets nothing, no ids.
    for bad in [
        json!({ "ids": ids, "change": { "license": "free" } }),
        json!({ "ids": ids, "change": { "copyright": "  " } }),
        json!({ "ids": [], "change": { "copyright": "x" } }),
    ] {
        let (status, _) = call(&s.app, "POST", "/api/songs/details", &s.trusted, Some(bad)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    // An id that does not exist is reported, not an error.
    let (_, odd) = call(
        &s.app,
        "POST",
        "/api/songs/details",
        &s.trusted,
        Some(json!({ "ids": ["s_nothing"], "change": { "copyright": "x" } })),
    )
    .await;
    assert_eq!(odd["notFound"][0], "s_nothing");
}
