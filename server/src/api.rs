//! Login, logout, the current editor, invites, and the admin's editor list
//! (task 1b-02; routes in docs/DATA_SHAPES.md section 8).

use std::net::IpAddr;
use std::time::Instant;

use axum::Json;
use axum::extract::{FromRequestParts, Path, State};
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use crate::app::AppState;
use crate::auth::{
    self, CurrentAdmin, CurrentEditor, add_cookie, check_password_rules, clear_cookie, dummy_hash,
    hash_password, new_token, session_cookie, token_from_headers, token_hash, verify_password,
};
use crate::db::DbError;
use crate::editors::{self, AcceptOutcome, Editor, Role, looks_like_email, normalize_email};
use crate::error::ApiError;

/// How long an invite stays valid.
pub const INVITE_DAYS: u32 = 7;

/// The client's address as an extractor, so handlers can just ask for it.
pub struct ClientIp(pub Option<IpAddr>);

impl<S: Send + Sync> FromRequestParts<S> for ClientIp {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(ClientIp(auth::client_ip(parts)))
    }
}

pub(crate) fn ip_key(ip: Option<IpAddr>) -> String {
    format!(
        "ip:{}",
        ip.map_or("unknown".to_string(), |ip| ip.to_string())
    )
}

/// Refuses when either key has used up its failures. The address allows
/// more, because many people in one church share an address.
fn check_limits(
    state: &AppState,
    email_key: Option<&str>,
    ip_key: &str,
    now: Instant,
) -> Result<(), ApiError> {
    let wait = |result: Result<(), u64>| {
        result.map_err(|secs| ApiError::TooManyAttempts {
            retry_after_secs: secs,
        })
    };
    if let Some(key) = email_key {
        wait(state.limiter.check(key, now))?;
    }
    wait(state.ip_limiter.check(ip_key, now))
}

/// Runs a slow, CPU-heavy job (Argon2) off the async threads.
async fn blocking<T: Send + 'static>(
    job: impl FnOnce() -> T + Send + 'static,
) -> Result<T, ApiError> {
    tokio::task::spawn_blocking(job)
        .await
        .map_err(|_| ApiError::Internal(DbError::Worker))
}

#[derive(Deserialize)]
pub struct LoginBody {
    email: String,
    password: String,
}

/// `POST /api/login` → the editor, and a session cookie.
pub async fn login(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Json(body): Json<LoginBody>,
) -> Result<Response, ApiError> {
    let email = normalize_email(&body.email);
    let email_key = format!("email:{email}");
    let ip_key = ip_key(ip);
    let now = Instant::now();
    check_limits(&state, Some(&email_key), &ip_key, now)?;

    let lookup = email.clone();
    let found = state
        .db
        .call(move |c| editors::find_login(c, &lookup))
        .await?;
    let password = body.password;
    let editor = blocking(move || match found {
        Some((editor, hash)) => verify_password(&password, &hash).then_some(editor),
        None => {
            // Same work as a real check, so timing does not reveal unknown emails.
            verify_password(&password, dummy_hash());
            None
        }
    })
    .await?;

    let Some(editor) = editor else {
        state.limiter.record_failure(&email_key, now);
        state.ip_limiter.record_failure(&ip_key, now);
        return Err(ApiError::WrongLogin);
    };
    state.limiter.clear(&email_key);
    start_session(&state, editor, StatusCode::OK).await
}

/// Creates a session for `editor` and replies with the editor and the cookie.
async fn start_session(
    state: &AppState,
    editor: Editor,
    status: StatusCode,
) -> Result<Response, ApiError> {
    let token = new_token();
    let hash = token_hash(&token);
    let id = editor.id;
    state
        .db
        .call(move |c| editors::create_session(c, id, &hash, auth::SESSION_DAYS))
        .await?;
    let mut response = (status, Json(editor)).into_response();
    add_cookie(
        response.headers_mut(),
        session_cookie(&token, state.secure_cookies),
    );
    Ok(response)
}

/// `POST /api/logout`: ends this session. Works even if it already ended.
pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    if let Some(token) = token_from_headers(&headers) {
        let hash = token_hash(&token);
        state
            .db
            .call(move |c| editors::delete_session(c, &hash))
            .await?;
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    add_cookie(response.headers_mut(), clear_cookie(state.secure_cookies));
    Ok(response)
}

/// `GET /api/me` → the logged-in editor, or 401.
pub async fn me(CurrentEditor(editor): CurrentEditor) -> Json<Editor> {
    Json(editor)
}

#[derive(Deserialize)]
pub struct AcceptBody {
    token: String,
    password: String,
}

/// `POST /api/invites/accept` → creates the account, logs in (201).
pub async fn accept_invite(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Json(body): Json<AcceptBody>,
) -> Result<Response, ApiError> {
    let ip_key = ip_key(ip);
    let now = Instant::now();
    check_limits(&state, None, &ip_key, now)?;
    check_password_rules(&body.password)?;

    let password = body.password;
    let password_hash = blocking(move || hash_password(&password)).await?;
    let hash = token_hash(body.token.trim());
    let outcome = state
        .db
        .call(move |c| editors::accept_invite(c, &hash, &password_hash))
        .await?;
    match outcome {
        AcceptOutcome::Accepted(editor) => start_session(&state, editor, StatusCode::CREATED).await,
        AcceptOutcome::Invalid => {
            // Guessing tokens counts as failed attempts.
            state.ip_limiter.record_failure(&ip_key, now);
            Err(ApiError::InviteInvalid)
        }
        AcceptOutcome::EmailTaken => Err(ApiError::EmailTaken),
    }
}

/// `GET /api/admin/editors` → every editor (admin only).
pub async fn list_editors(
    _admin: CurrentAdmin,
    State(state): State<AppState>,
) -> Result<Json<Vec<Editor>>, ApiError> {
    Ok(Json(state.db.call(editors::list_editors).await?))
}

#[derive(Deserialize)]
pub struct InviteBody {
    email: String,
    role: Role,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InviteReply {
    /// Shown once, to the admin, who passes it on. Only its hash is stored.
    token: String,
    email: String,
    role: Role,
    expires_at: String,
}

/// `POST /api/admin/editors/invite` → a one-time invite token (201).
pub async fn invite_editor(
    CurrentAdmin(admin): CurrentAdmin,
    State(state): State<AppState>,
    Json(body): Json<InviteBody>,
) -> Result<(StatusCode, Json<InviteReply>), ApiError> {
    let email = normalize_email(&body.email);
    if !looks_like_email(&email) {
        return Err(ApiError::BadRequest(
            "that does not look like an email address".into(),
        ));
    }
    let token = new_token();
    let hash = token_hash(&token);
    let (stored_email, role) = (email.clone(), body.role);
    let expires_at = state
        .db
        .call(move |c| {
            if editors::active_email_exists(c, &stored_email)? {
                return Ok(None);
            }
            editors::create_invite(c, &hash, &stored_email, role, Some(admin.id), INVITE_DAYS)
                .map(Some)
        })
        .await?
        .ok_or(ApiError::EmailTaken)?;
    Ok((
        StatusCode::CREATED,
        Json(InviteReply {
            token,
            email,
            role,
            expires_at,
        }),
    ))
}

/// `DELETE /api/admin/editors/{id}`: disables the editor and ends their sessions.
pub async fn remove_editor(
    CurrentAdmin(admin): CurrentAdmin,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    if id == admin.id {
        // Otherwise the last admin could lock everyone out.
        return Err(ApiError::BadRequest("you cannot remove yourself".into()));
    }
    let removed = state
        .db
        .call(move |c| editors::disable_editor(c, id))
        .await?;
    if removed {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use axum::Router;
    use axum::body::Body;
    use axum::http::Request;
    use axum::http::header::{CONTENT_TYPE, COOKIE, SET_COOKIE};
    use http_body_util::BodyExt;
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use super::*;
    use crate::app::{LOGIN_FAILURES, router};
    use crate::db::Db;

    const ADMIN_PASSWORD: &str = "admin password 1";

    /// A router with one admin, admin@example.org.
    async fn setup() -> (Router, Db) {
        let db = Db::open_in_memory().unwrap();
        let hash = hash_password(ADMIN_PASSWORD);
        db.call(move |c| editors::create_editor(c, "admin@example.org", &hash, Role::Admin, true))
            .await
            .unwrap();
        let app = router(
            AppState::new(
                db.clone(),
                true,
                std::env::temp_dir().join("webpresent-unused-library"),
            ),
            std::path::Path::new("no-static-files"),
        );
        (app, db)
    }

    struct Reply {
        status: StatusCode,
        cookie: Option<String>,
        body: Value,
    }

    async fn call(
        app: &Router,
        method: &str,
        uri: &str,
        cookie: Option<&str>,
        body: Option<Value>,
    ) -> Reply {
        let mut request = Request::builder().method(method).uri(uri);
        if let Some(token) = cookie {
            request = request.header(COOKIE, format!("session={token}"));
        }
        let request = match body {
            Some(json) => request
                .header(CONTENT_TYPE, "application/json")
                .body(Body::from(json.to_string())),
            None => request.body(Body::empty()),
        }
        .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let cookie = response
            .headers()
            .get(SET_COOKIE)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("session="))
            .and_then(|v| v.split(';').next())
            .map(str::to_string);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        Reply {
            status,
            cookie,
            body,
        }
    }

    async fn login(app: &Router, email: &str, password: &str) -> Reply {
        call(
            app,
            "POST",
            "/api/login",
            None,
            Some(json!({ "email": email, "password": password })),
        )
        .await
    }

    #[tokio::test]
    async fn login_me_logout() {
        let (app, _) = setup().await;
        assert_eq!(
            call(&app, "GET", "/api/me", None, None).await.status,
            StatusCode::UNAUTHORIZED
        );

        let wrong = login(&app, "admin@example.org", "not the password").await;
        assert_eq!(wrong.status, StatusCode::UNAUTHORIZED);
        assert_eq!(wrong.body["error"], "wrong_login");
        assert_eq!(wrong.cookie, None);

        // Email is matched without case and spaces.
        let ok = login(&app, "  Admin@Example.ORG ", ADMIN_PASSWORD).await;
        assert_eq!(ok.status, StatusCode::OK);
        assert_eq!(ok.body["email"], "admin@example.org");
        assert_eq!(ok.body["role"], "admin");
        assert!(ok.body.get("passwordHash").is_none());
        let token = ok.cookie.expect("session cookie");

        let me = call(&app, "GET", "/api/me", Some(&token), None).await;
        assert_eq!(me.status, StatusCode::OK);
        assert_eq!(me.body["email"], "admin@example.org");

        let out = call(&app, "POST", "/api/logout", Some(&token), None).await;
        assert_eq!(out.status, StatusCode::NO_CONTENT);
        assert_eq!(out.cookie.as_deref(), Some(""), "cookie cleared");
        assert_eq!(
            call(&app, "GET", "/api/me", Some(&token), None)
                .await
                .status,
            StatusCode::UNAUTHORIZED
        );
    }

    #[tokio::test]
    async fn unknown_email_and_wrong_password_look_the_same() {
        let (app, _) = setup().await;
        let unknown = login(&app, "nobody@example.org", "whatever pass").await;
        let wrong = login(&app, "admin@example.org", "whatever pass").await;
        assert_eq!(unknown.status, wrong.status);
        assert_eq!(unknown.body, wrong.body);
    }

    #[tokio::test]
    async fn too_many_wrong_passwords_are_refused_even_with_the_right_one() {
        let (app, _) = setup().await;
        for _ in 0..LOGIN_FAILURES {
            assert_eq!(
                login(&app, "admin@example.org", "bad password")
                    .await
                    .status,
                StatusCode::UNAUTHORIZED
            );
        }
        let blocked = login(&app, "admin@example.org", ADMIN_PASSWORD).await;
        assert_eq!(blocked.status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(blocked.body["error"], "too_many_attempts");
    }

    #[tokio::test]
    async fn invite_accept_and_roles() {
        let (app, _) = setup().await;
        let admin = login(&app, "admin@example.org", ADMIN_PASSWORD)
            .await
            .cookie
            .unwrap();

        let invite = call(
            &app,
            "POST",
            "/api/admin/editors/invite",
            Some(&admin),
            Some(json!({ "email": "Sita@Example.org", "role": "editor" })),
        )
        .await;
        assert_eq!(invite.status, StatusCode::CREATED);
        assert_eq!(invite.body["email"], "sita@example.org");
        let token = invite.body["token"].as_str().unwrap().to_string();

        // Too short a password is refused before the invite is used.
        let short = call(
            &app,
            "POST",
            "/api/invites/accept",
            None,
            Some(json!({ "token": token, "password": "short" })),
        )
        .await;
        assert_eq!(short.status, StatusCode::BAD_REQUEST);

        let accepted = call(
            &app,
            "POST",
            "/api/invites/accept",
            None,
            Some(json!({ "token": token, "password": "sita's long password" })),
        )
        .await;
        assert_eq!(accepted.status, StatusCode::CREATED);
        assert_eq!(accepted.body["role"], "editor");
        assert_eq!(accepted.body["trusted"], false);
        let sita = accepted.cookie.expect("logged in after accepting");

        // Used once only.
        let again = call(
            &app,
            "POST",
            "/api/invites/accept",
            None,
            Some(json!({ "token": token, "password": "another long password" })),
        )
        .await;
        assert_eq!(again.body["error"], "invite_invalid");

        // An editor is not an admin.
        assert_eq!(
            call(&app, "GET", "/api/admin/editors", Some(&sita), None)
                .await
                .status,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            call(&app, "GET", "/api/admin/editors", None, None)
                .await
                .status,
            StatusCode::UNAUTHORIZED
        );

        // The admin sees both; inviting an existing editor is refused.
        let list = call(&app, "GET", "/api/admin/editors", Some(&admin), None).await;
        assert_eq!(list.body.as_array().unwrap().len(), 2);
        let dup = call(
            &app,
            "POST",
            "/api/admin/editors/invite",
            Some(&admin),
            Some(json!({ "email": "sita@example.org", "role": "editor" })),
        )
        .await;
        assert_eq!(dup.status, StatusCode::CONFLICT);
        let bad = call(
            &app,
            "POST",
            "/api/admin/editors/invite",
            Some(&admin),
            Some(json!({ "email": "not-an-email", "role": "editor" })),
        )
        .await;
        assert_eq!(bad.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn removing_an_editor_ends_their_sessions() {
        let (app, db) = setup().await;
        let admin = login(&app, "admin@example.org", ADMIN_PASSWORD)
            .await
            .cookie
            .unwrap();
        let hash = hash_password("ram's long password");
        let ram = db
            .call(move |c| editors::create_editor(c, "ram@example.org", &hash, Role::Editor, false))
            .await
            .unwrap();
        let ram_session = login(&app, "ram@example.org", "ram's long password")
            .await
            .cookie
            .unwrap();
        assert_eq!(
            call(&app, "GET", "/api/me", Some(&ram_session), None)
                .await
                .status,
            StatusCode::OK
        );

        let removed = call(
            &app,
            "DELETE",
            &format!("/api/admin/editors/{}", ram.id),
            Some(&admin),
            None,
        )
        .await;
        assert_eq!(removed.status, StatusCode::NO_CONTENT);
        assert_eq!(
            call(&app, "GET", "/api/me", Some(&ram_session), None)
                .await
                .status,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            login(&app, "ram@example.org", "ram's long password")
                .await
                .status,
            StatusCode::UNAUTHORIZED
        );

        // Not twice, not unknown ids, and never yourself.
        assert_eq!(
            call(
                &app,
                "DELETE",
                &format!("/api/admin/editors/{}", ram.id),
                Some(&admin),
                None
            )
            .await
            .status,
            StatusCode::NOT_FOUND
        );
        let me_admin = call(&app, "GET", "/api/me", Some(&admin), None).await;
        let self_id = me_admin.body["id"].as_i64().unwrap();
        let own = call(
            &app,
            "DELETE",
            &format!("/api/admin/editors/{self_id}"),
            Some(&admin),
            None,
        )
        .await;
        assert_eq!(own.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn forms_from_other_sites_are_refused() {
        // A cross-site form can only send form encoding, not JSON.
        let (app, _) = setup().await;
        let request = Request::builder()
            .method("POST")
            .uri("/api/login")
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from("email=admin%40example.org&password=x"))
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }
}
