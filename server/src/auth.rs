//! Passwords, session tokens, cookies, and the extractors that tell a
//! handler who is logged in.

use std::net::{IpAddr, SocketAddr};

use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use axum::extract::{ConnectInfo, FromRef, FromRequestParts};
use axum::http::header::{COOKIE, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue};
use sha2::{Digest, Sha256};

use crate::app::AppState;
use crate::editors::{self, Editor, Role};
use crate::error::ApiError;

/// Name of the session cookie.
pub const COOKIE_NAME: &str = "session";
/// How long a login lasts.
pub const SESSION_DAYS: u32 = 30;
/// Passwords shorter than this are refused. Long passphrases are encouraged.
pub const MIN_PASSWORD_CHARS: usize = 10;
/// Argon2 hashes the whole input; a cap stops someone sending megabytes.
pub const MAX_PASSWORD_CHARS: usize = 256;

/// Hashes a password with Argon2id and a fresh random salt. Slow on
/// purpose (about 50 ms), so call it from a blocking thread.
pub fn hash_password(password: &str) -> String {
    let mut salt_bytes = [0u8; 16];
    getrandom::fill(&mut salt_bytes).expect("the operating system's random source");
    let salt = SaltString::encode_b64(&salt_bytes).expect("16 bytes is a valid salt length");
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        // Hashing only fails for absurd parameters, which we never pass.
        .expect("argon2 hashing with default parameters")
        .to_string()
}

/// Checks a password against a stored hash. A malformed hash counts as a
/// wrong password, not a crash.
pub fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .map(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
        .unwrap_or(false)
}

/// A hash of a password nobody knows. Logging in with an unknown email
/// still runs one verification against it, so the reply takes as long as
/// for a real account and does not reveal which emails exist.
pub fn dummy_hash() -> &'static str {
    // `OnceLock` computes the value the first time and keeps it.
    static HASH: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    HASH.get_or_init(|| hash_password("not a real password, only for timing"))
}

pub fn check_password_rules(password: &str) -> Result<(), ApiError> {
    let chars = password.chars().count();
    if chars < MIN_PASSWORD_CHARS {
        return Err(ApiError::BadRequest(format!(
            "the password needs at least {MIN_PASSWORD_CHARS} characters"
        )));
    }
    if chars > MAX_PASSWORD_CHARS {
        return Err(ApiError::BadRequest(format!(
            "the password may have at most {MAX_PASSWORD_CHARS} characters"
        )));
    }
    Ok(())
}

/// A new random token (32 bytes from the operating system), as hex.
pub fn new_token() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("the operating system's random source");
    to_hex(&bytes)
}

/// What is stored for a token: its SHA-256, as hex.
pub fn token_hash(token: &str) -> String {
    to_hex(&Sha256::digest(token.as_bytes()))
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The `Set-Cookie` value for a new session. `HttpOnly`: page scripts
/// cannot read it. `SameSite=Lax`: other sites' requests do not carry it,
/// which (with JSON-only request bodies) blocks cross-site request forgery.
pub fn session_cookie(token: &str, secure: bool) -> HeaderValue {
    let max_age = u64::from(SESSION_DAYS) * 24 * 60 * 60;
    let secure = if secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}"
    ))
    .expect("cookie text is ASCII")
}

/// The `Set-Cookie` value that deletes the session cookie.
pub fn clear_cookie(secure: bool) -> HeaderValue {
    let secure = if secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{COOKIE_NAME}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure}"
    ))
    .expect("cookie text is ASCII")
}

/// The session token from the request's Cookie header, if any.
pub fn token_from_headers(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == COOKIE_NAME)
        .map(|(_, value)| value.to_string())
        .filter(|value| !value.is_empty())
}

pub fn add_cookie(headers: &mut HeaderMap, cookie: HeaderValue) {
    headers.append(SET_COOKIE, cookie);
}

/// Put on every request (as an extension, see main.rs) when
/// `WEBPRESENT_TRUST_PRIVATE_PROXY` is on: the reverse proxy reaches the
/// server from a private network address (a Docker network), not 127.0.0.1.
#[derive(Debug, Clone, Copy)]
pub struct TrustPrivateProxy;

/// 10/8, 172.16/12, 192.168/16, and IPv6 unique local (fc00::/7).
fn is_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_private(),
        IpAddr::V6(v6) => v6.is_unique_local(),
    }
}

/// The client's address, for rate limits.
///
/// Behind Caddy every connection comes from 127.0.0.1, and Caddy puts the
/// real address in `X-Forwarded-For`. That header is only believed when
/// the connection itself is from this machine (or, with
/// `TrustPrivateProxy`, from a private network); from anywhere else anyone
/// could write it.
pub fn client_ip(parts: &Parts) -> Option<IpAddr> {
    let peer = parts
        .extensions
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip())?;
    let trust_private = parts.extensions.get::<TrustPrivateProxy>().is_some();
    if peer.is_loopback() || (trust_private && is_private(peer)) {
        let forwarded = parts
            .headers
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            // Caddy appends the address it saw last.
            .and_then(|v| v.rsplit(',').next())
            .and_then(|v| v.trim().parse().ok());
        return Some(forwarded.unwrap_or(peer));
    }
    Some(peer)
}

/// The logged-in editor. Put it in a handler's arguments to require a
/// login: Axum calls `from_request_parts` first, and the handler only runs
/// when it succeeds; otherwise the reply is 401.
#[derive(Debug, Clone)]
pub struct CurrentEditor(pub Editor);

impl<S> FromRequestParts<S> for CurrentEditor
where
    // The router's state can be turned into our AppState.
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let state = AppState::from_ref(state);
        let token = token_from_headers(&parts.headers).ok_or(ApiError::NotLoggedIn)?;
        let hash = token_hash(&token);
        let editor = state
            .db
            .call(move |conn| editors::editor_for_session(conn, &hash))
            .await?
            .ok_or(ApiError::NotLoggedIn)?;
        Ok(CurrentEditor(editor))
    }
}

/// Like [`CurrentEditor`], but only for admins (403 for other editors).
#[derive(Debug, Clone)]
pub struct CurrentAdmin(pub Editor);

impl<S> FromRequestParts<S> for CurrentAdmin
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let CurrentEditor(editor) = CurrentEditor::from_request_parts(parts, state).await?;
        if editor.role != Role::Admin {
            return Err(ApiError::Forbidden);
        }
        Ok(CurrentAdmin(editor))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwords_hash_and_verify() {
        let hash = hash_password("correct horse battery");
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify_password("correct horse battery", &hash));
        assert!(!verify_password("wrong horse battery", &hash));
        assert!(!verify_password("anything", "not a hash"));
        // Same password, different salt: different hashes.
        assert_ne!(hash, hash_password("correct horse battery"));
    }

    #[test]
    fn password_rules() {
        assert!(check_password_rules("short").is_err());
        assert!(check_password_rules("long enough pass").is_ok());
        assert!(check_password_rules(&"x".repeat(MAX_PASSWORD_CHARS + 1)).is_err());
        // Counted in characters, so a Nepali passphrase is not penalised for its bytes.
        assert!(check_password_rules("मेरो गोप्य शब्द").is_ok());
    }

    #[test]
    fn tokens_are_random_and_hashed() {
        let (a, b) = (new_token(), new_token());
        assert_eq!(a.len(), 64);
        assert_ne!(a, b);
        assert_eq!(token_hash(&a), token_hash(&a));
        assert_ne!(token_hash(&a), a);
    }

    #[test]
    fn reads_the_session_cookie() {
        let mut headers = HeaderMap::new();
        headers.insert(
            COOKIE,
            HeaderValue::from_static("theme=dark; session=abc123; other=1"),
        );
        assert_eq!(token_from_headers(&headers).as_deref(), Some("abc123"));
        headers.insert(COOKIE, HeaderValue::from_static("session="));
        assert_eq!(token_from_headers(&headers), None);
    }

    fn parts(peer: &str, forwarded: Option<&str>) -> Parts {
        let mut request = axum::http::Request::builder().uri("/api/login");
        if let Some(value) = forwarded {
            request = request.header("x-forwarded-for", value);
        }
        let mut request = request.body(()).unwrap();
        request
            .extensions_mut()
            .insert(ConnectInfo(peer.parse::<SocketAddr>().unwrap()));
        request.into_parts().0
    }

    #[test]
    fn forwarded_address_is_believed_only_from_this_machine() {
        // Behind Caddy (a local connection): the forwarded address counts.
        let ip = client_ip(&parts("127.0.0.1:5000", Some("198.51.100.7, 203.0.113.9")));
        assert_eq!(ip, Some("203.0.113.9".parse().unwrap()));
        // A direct connection from outside: the header is ignored, it could be made up.
        let ip = client_ip(&parts("203.0.113.50:5000", Some("10.0.0.1")));
        assert_eq!(ip, Some("203.0.113.50".parse().unwrap()));
        // Local without the header: the local address.
        assert_eq!(
            client_ip(&parts("[::1]:5000", None)),
            Some("::1".parse().unwrap())
        );
        // A private-network peer is not believed unless the setting is on.
        let ip = client_ip(&parts("172.18.0.5:5000", Some("198.51.100.7")));
        assert_eq!(ip, Some("172.18.0.5".parse().unwrap()));
    }

    #[test]
    fn forwarded_address_from_a_private_proxy_when_trusted() {
        let trusted = |peer: &str, forwarded: Option<&str>| {
            let mut p = parts(peer, forwarded);
            p.extensions.insert(TrustPrivateProxy);
            client_ip(&p)
        };
        // Traefik on a Docker network.
        assert_eq!(
            trusted("172.18.0.5:5000", Some("198.51.100.7")),
            Some("198.51.100.7".parse().unwrap())
        );
        // A public peer is still never believed.
        assert_eq!(
            trusted("203.0.113.50:5000", Some("10.0.0.1")),
            Some("203.0.113.50".parse().unwrap())
        );
    }

    #[test]
    fn cookie_attributes() {
        let cookie = session_cookie("t", true);
        let text = cookie.to_str().unwrap();
        for part in [
            "session=t",
            "HttpOnly",
            "SameSite=Lax",
            "Path=/",
            "Secure",
            "Max-Age=2592000",
        ] {
            assert!(text.contains(part), "{text} lacks {part}");
        }
        assert!(
            !session_cookie("t", false)
                .to_str()
                .unwrap()
                .contains("Secure")
        );
        assert!(clear_cookie(true).to_str().unwrap().contains("Max-Age=0"));
    }
}
