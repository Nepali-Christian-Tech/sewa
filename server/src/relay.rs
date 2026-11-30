//! The live relay (task 1c-02; PLAN.md "Live connections", docs/DATA_SHAPES.md
//! section 6): WebSocket rooms held in memory, nothing stored.
//!
//! An operator makes a room and gets three keys: a secret operator token,
//! a display code (view only), and a remote code (may control). Every
//! device joins `GET /ws/session/{key}`; the key decides its role.
//!
//! The relay passes the live messages along without reading them, except
//! for their `type`:
//! - from the operator: to every device in the room;
//! - from a display or remote: to the operator only;
//! - `cmd` from a display is dropped (a display may only watch);
//! - an `rtc-offer` (task 1c-05) from a device gets its true `role`
//!   written in by the relay, so the operator knows whether a direct
//!   (WebRTC) link may carry commands, whatever the device claims.
//!
//! When the operator's connection drops (a reload, a network blip), the
//! room and its devices wait `OPERATOR_GRACE` for it to come back; then
//! the devices are told the session ended and the room is removed.
//!
//! Locking: one `std::sync::Mutex` around the room table. It is only held
//! for short, non-async bookkeeping (never across an `.await`), which is
//! what a plain mutex is right for.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::ws::{CloseFrame, Message, Utf8Bytes, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use serde_json::json;
use tokio::sync::mpsc;

use crate::api::{ClientIp, ip_key};
use crate::app::AppState;
use crate::auth::new_token;
use crate::error::ApiError;

/// Devices (displays and remotes) in one room, besides the operator.
pub const MAX_DEVICES: usize = 20;
/// Open rooms made from one address, unless WEBPRESENT_ROOMS_PER_ADDRESS
/// says otherwise (a load test from one machine needs more).
pub const MAX_ROOMS_PER_ADDRESS: usize = 5;
/// Largest message accepted; a state with a long slide is a few KB.
pub const MAX_MESSAGE_BYTES: usize = 64 * 1024;
/// Per-connection read buffer. The library's default is 128 KB, which the
/// load check (task 1c-06) showed costs about 130 KB of memory per idle
/// connection; live messages are small, and the buffer grows if needed.
const READ_BUFFER_BYTES: usize = 4 * 1024;
/// What one stuck connection may pile up before it is given up on.
const MAX_WRITE_BUFFER_BYTES: usize = 1024 * 1024;
/// Messages a display or remote may send per second (heartbeats need ~1).
const DEVICE_RATE: u32 = 20;
/// Messages the operator may send per second (states, pings).
const OPERATOR_RATE: u32 = 60;
/// How long a room waits for its operator to come back.
pub const OPERATOR_GRACE: Duration = Duration::from_secs(10 * 60);
/// A room lasts at most this long; a new service makes a new one.
pub const ROOM_LIFETIME: Duration = Duration::from_secs(24 * 60 * 60);
/// Messages waiting for one slow connection before newer ones are dropped.
const QUEUE: usize = 64;
/// Close code sent to devices when their room ends (4000-4999 are ours).
const CLOSE_ENDED: u16 = 4000;
/// Close code for an operator connection replaced by a newer one.
const CLOSE_REPLACED: u16 = 4001;

/// Letters for codes: upper case and digits, without look-alikes (0 O 1 I L).
const CODE_LETTERS: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
const CODE_LENGTH: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Operator,
    Display,
    Remote,
}

/// Where a message goes.
#[derive(Debug, PartialEq, Eq)]
enum Route {
    Devices,
    Operator,
    Drop,
}

/// Decides where a message from `from` goes, by its `type` only.
fn route(from: Role, text: &str) -> Route {
    #[derive(serde::Deserialize)]
    struct Kind<'a> {
        #[serde(borrow, rename = "type")]
        kind: Option<std::borrow::Cow<'a, str>>,
    }
    let Ok(Kind { kind: Some(kind) }) = serde_json::from_str::<Kind>(text) else {
        return Route::Drop; // not a live message
    };
    match from {
        Role::Operator => Route::Devices,
        Role::Display if kind == "cmd" => Route::Drop,
        Role::Display | Role::Remote => Route::Operator,
    }
}

/// One connection's outgoing queue.
type Outbox = mpsc::Sender<Message>;

struct Device {
    outbox: Outbox,
}

struct Room {
    operator: Option<(u64, Outbox)>,
    devices: HashMap<u64, Device>,
    created: Instant,
    /// When the operator's connection dropped, while it is away.
    operator_gone: Option<Instant>,
    owner: String,
    operator_token: String,
    display_code: String,
    remote_code: String,
}

#[derive(Default)]
struct Table {
    rooms: HashMap<String, Room>,
    /// Any key (operator token, display code, remote code) → room id and role.
    keys: HashMap<String, (String, Role)>,
    next_connection: u64,
}

/// The relay's state, shared by every request through `AppState`.
pub struct Relay {
    table: Mutex<Table>,
    max_rooms: usize,
    per_address: usize,
}

/// What the operator gets when making a room, and sends back to restore one.
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomKeys {
    pub operator_token: String,
    pub display_code: String,
    pub remote_code: String,
}

/// How many rooms and devices there are now (for the health check and 1c-06).
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Counts {
    pub rooms: usize,
    pub connections: usize,
}

fn new_code() -> String {
    let mut bytes = [0u8; CODE_LENGTH];
    getrandom::fill(&mut bytes).expect("the operating system's random source");
    bytes
        .iter()
        .map(|b| CODE_LETTERS[usize::from(*b) % CODE_LETTERS.len()] as char)
        .collect()
}

fn is_room_code(code: &str) -> bool {
    code.len() == CODE_LENGTH && code.bytes().all(|b| CODE_LETTERS.contains(&b))
}

/// Codes are typed on phones: ignore case, spaces, and dashes.
pub fn normalize_code(code: &str) -> String {
    code.chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect::<String>()
        .to_uppercase()
}

impl Relay {
    pub fn new(max_rooms: usize) -> Self {
        Self::with_limits(max_rooms, MAX_ROOMS_PER_ADDRESS)
    }

    pub fn with_limits(max_rooms: usize, per_address: usize) -> Self {
        Relay {
            table: Mutex::new(Table::default()),
            max_rooms,
            per_address,
        }
    }

    /// A poisoned lock (a panic while held) still holds a usable table.
    fn lock(&self) -> MutexGuard<'_, Table> {
        self.table.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub fn counts(&self) -> Counts {
        let table = self.lock();
        Counts {
            rooms: table.rooms.len(),
            connections: table
                .rooms
                .values()
                .map(|r| r.devices.len() + usize::from(r.operator.is_some()))
                .sum(),
        }
    }

    /// Makes a room for `owner` (a client address key). With `restore`,
    /// the room gets those keys again: after a server restart the operator
    /// asks for its room back, and screens still trying the old code get
    /// in again without anyone typing a new one.
    pub fn create(&self, owner: &str, restore: Option<RoomKeys>) -> Result<RoomKeys, ApiError> {
        let mut table = self.lock();
        if table.rooms.len() >= self.max_rooms {
            return Err(ApiError::Busy);
        }
        if table.rooms.values().filter(|r| r.owner == owner).count() >= self.per_address {
            return Err(ApiError::TooManyAttempts {
                retry_after_secs: 10 * 60,
            });
        }
        let (operator_token, display_code, remote_code) = match restore {
            Some(keys) => {
                let valid = keys.operator_token.len() == 64
                    && keys.operator_token.bytes().all(|b| b.is_ascii_hexdigit())
                    && is_room_code(&keys.display_code)
                    && is_room_code(&keys.remote_code)
                    && keys.display_code != keys.remote_code;
                if !valid {
                    return Err(ApiError::BadRequest("these are not room keys".into()));
                }
                let taken = [&keys.operator_token, &keys.display_code, &keys.remote_code]
                    .iter()
                    .any(|k| table.keys.contains_key(k.as_str()));
                if taken {
                    return Err(ApiError::Conflict);
                }
                (keys.operator_token, keys.display_code, keys.remote_code)
            }
            None => {
                // `loop` with `break value` picks fresh codes until none is taken.
                let (d, r) = loop {
                    let (d, r) = (new_code(), new_code());
                    if d != r && !table.keys.contains_key(&d) && !table.keys.contains_key(&r) {
                        break (d, r);
                    }
                };
                (new_token(), d, r)
            }
        };
        let id = new_token();
        for (key, role) in [
            (&operator_token, Role::Operator),
            (&display_code, Role::Display),
            (&remote_code, Role::Remote),
        ] {
            table.keys.insert(key.clone(), (id.clone(), role));
        }
        table.rooms.insert(
            id,
            Room {
                operator: None,
                devices: HashMap::new(),
                created: Instant::now(),
                // Counts as "away" until the operator first connects, so
                // a room nobody ever joins is cleaned up like any other.
                operator_gone: Some(Instant::now()),
                owner: owner.to_string(),
                operator_token: operator_token.clone(),
                display_code: display_code.clone(),
                remote_code: remote_code.clone(),
            },
        );
        Ok(RoomKeys {
            operator_token,
            display_code,
            remote_code,
        })
    }

    /// The room and role a key opens, if any.
    fn find(&self, key: &str) -> Option<(String, Role)> {
        let table = self.lock();
        table
            .keys
            .get(key)
            .or_else(|| table.keys.get(&normalize_code(key)))
            .cloned()
    }

    fn is_full(&self, room: &str) -> bool {
        self.lock()
            .rooms
            .get(room)
            .is_none_or(|r| r.devices.len() >= MAX_DEVICES)
    }

    /// Adds a connection; returns its id, or None if the room is gone or full.
    fn join(&self, room_id: &str, role: Role, outbox: Outbox) -> Option<u64> {
        let mut table = self.lock();
        table.next_connection += 1;
        let id = table.next_connection;
        let room = table.rooms.get_mut(room_id)?;
        if role == Role::Operator {
            // A newer operator connection (a reload) replaces the old one.
            if let Some((_, old)) = room.operator.replace((id, outbox)) {
                let _ = old.try_send(close(CLOSE_REPLACED, "replaced"));
            }
            room.operator_gone = None;
        } else {
            if room.devices.len() >= MAX_DEVICES {
                return None;
            }
            room.devices.insert(id, Device { outbox });
        }
        Some(id)
    }

    fn leave(&self, room_id: &str, connection: u64) {
        let mut table = self.lock();
        let Some(room) = table.rooms.get_mut(room_id) else {
            return;
        };
        if room
            .operator
            .as_ref()
            .is_some_and(|(id, _)| *id == connection)
        {
            room.operator = None;
            room.operator_gone = Some(Instant::now());
        } else {
            room.devices.remove(&connection);
        }
    }

    /// Passes a message on. `try_send` never waits: a connection that is
    /// too slow to keep up loses messages rather than holding up others
    /// (the next state replaces the lost one anyway).
    fn deliver(&self, room_id: &str, from: Role, text: Utf8Bytes) {
        let target = route(from, text.as_str());
        let text = stamp_role(from, text);
        let table = self.lock();
        let Some(room) = table.rooms.get(room_id) else {
            return;
        };
        match target {
            Route::Devices => {
                for device in room.devices.values() {
                    let _ = device.outbox.try_send(Message::Text(text.clone()));
                }
            }
            Route::Operator => {
                if let Some((_, outbox)) = &room.operator {
                    let _ = outbox.try_send(Message::Text(text));
                }
            }
            Route::Drop => {}
        }
    }

    /// Removes rooms whose operator has been away too long or that are too
    /// old, telling their devices. Returns how many went.
    pub fn sweep(&self, now: Instant) -> usize {
        let mut table = self.lock();
        let ended: Vec<String> = table
            .rooms
            .iter()
            .filter(|(_, r)| {
                r.operator_gone
                    .is_some_and(|since| now.duration_since(since) >= OPERATOR_GRACE)
                    || now.duration_since(r.created) >= ROOM_LIFETIME
            })
            .map(|(id, _)| id.clone())
            .collect();
        for id in &ended {
            if let Some(room) = table.rooms.remove(id) {
                for device in room.devices.values() {
                    let _ = device.outbox.try_send(close(CLOSE_ENDED, "session ended"));
                }
                if let Some((_, outbox)) = &room.operator {
                    let _ = outbox.try_send(close(CLOSE_ENDED, "session ended"));
                }
                for key in [room.operator_token, room.display_code, room.remote_code] {
                    table.keys.remove(&key);
                }
            }
        }
        ended.len()
    }

    /// Ends a room at the operator's request (Stop sharing).
    pub fn end(&self, operator_token: &str) -> bool {
        let Some((room_id, Role::Operator)) = self.find(operator_token) else {
            return false;
        };
        // Mark it long gone, then sweep it like any expired room.
        {
            let mut table = self.lock();
            if let Some(room) = table.rooms.get_mut(&room_id) {
                room.operator_gone = Some(Instant::now() - OPERATOR_GRACE);
            }
        }
        self.sweep(Instant::now()) > 0
    }
}

/// An `rtc-offer` from a display or remote, with `role` set to what the
/// connection really is. Every other message passes through untouched
/// (and unparsed beyond its type).
fn stamp_role(from: Role, text: Utf8Bytes) -> Utf8Bytes {
    let role = match from {
        Role::Display => "display",
        Role::Remote => "remote",
        Role::Operator => return text,
    };
    if !text.as_str().contains("\"rtc-offer\"") {
        return text;
    }
    let Ok(mut value) = serde_json::from_str::<serde_json::Value>(text.as_str()) else {
        return text;
    };
    if value["type"] != "rtc-offer" {
        return text;
    }
    value["role"] = serde_json::Value::from(role);
    Utf8Bytes::from(value.to_string())
}

fn close(code: u16, reason: &'static str) -> Message {
    Message::Close(Some(CloseFrame {
        code,
        reason: Utf8Bytes::from_static(reason),
    }))
}

/// Runs for as long as the server does: every 30 seconds, ended rooms go.
pub async fn keep_sweeping(relay: Arc<Relay>) {
    let mut timer = tokio::time::interval(Duration::from_secs(30));
    loop {
        timer.tick().await;
        let ended = relay.sweep(Instant::now());
        if ended > 0 {
            tracing::info!(ended, "relay rooms ended");
        }
    }
}

// --- HTTP and WebSocket handlers ---

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub struct CreateBody {
    restore: Option<RoomKeys>,
}

/// `POST /api/rooms` `{ restore? }` → `{ operatorToken, displayCode, remoteCode }`
/// (201). No login. At most 5 open rooms per address, and the server-wide
/// cap. `restore` asks for a room with keys it had before (409 if taken).
pub async fn create_room(
    State(state): State<AppState>,
    ip: ClientIp,
    body: Option<Json<CreateBody>>,
) -> Result<(StatusCode, Json<RoomKeys>), ApiError> {
    let restore = body.and_then(|Json(b)| b.restore);
    let keys = state.relay.create(&ip_key(ip.0), restore)?;
    Ok((StatusCode::CREATED, Json(keys)))
}

/// `POST /api/rooms/end` `{ operatorToken }` → 204: the operator stopped
/// sharing; devices are told the session ended.
pub async fn end_room(
    State(state): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> StatusCode {
    let token = body["operatorToken"].as_str().unwrap_or_default();
    state.relay.end(token);
    StatusCode::NO_CONTENT
}

/// `GET /api/rooms/exists/{key}` → 204 if the key opens a room, else 404.
/// A browser cannot tell why a WebSocket failed; this tells a wrong or
/// ended code apart from being offline. Misses count like failed joins.
pub async fn exists(
    State(state): State<AppState>,
    Path(key): Path<String>,
    ip: ClientIp,
) -> Response {
    let guess_key = format!("code:{}", ip_key(ip.0));
    let now = Instant::now();
    if let Err(retry_after_secs) = state.public_limiter.check(&guess_key, now) {
        return ApiError::TooManyAttempts { retry_after_secs }.into_response();
    }
    if state.relay.find(&key).is_some() {
        StatusCode::NO_CONTENT.into_response()
    } else {
        state.public_limiter.record_failure(&guess_key, now);
        ApiError::NotFound.into_response()
    }
}

/// `GET /ws/session/{key}`: join a room. An unknown key is a 404 and
/// counts against the address (so codes cannot be guessed by trying).
pub async fn connect(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    Path(key): Path<String>,
    ip: ClientIp,
) -> Response {
    let guess_key = format!("code:{}", ip_key(ip.0));
    let now = Instant::now();
    if let Err(retry_after_secs) = state.public_limiter.check(&guess_key, now) {
        return ApiError::TooManyAttempts { retry_after_secs }.into_response();
    }
    let Some((room_id, role)) = state.relay.find(&key) else {
        state.public_limiter.record_failure(&guess_key, now);
        return ApiError::NotFound.into_response();
    };
    if role != Role::Operator && state.relay.is_full(&room_id) {
        return (
            StatusCode::CONFLICT,
            Json(json!({ "error": "room_full", "message": "this session has the most devices it allows" })),
        )
            .into_response();
    }
    let relay = Arc::clone(&state.relay);
    ws.max_message_size(MAX_MESSAGE_BYTES)
        .read_buffer_size(READ_BUFFER_BYTES)
        // Each send is flushed at once anyway; no write buffer to keep.
        .write_buffer_size(0)
        .max_write_buffer_size(MAX_WRITE_BUFFER_BYTES)
        .on_upgrade(move |socket| run(relay, room_id, role, socket))
}

/// One connection, until it closes: frames in are passed on; messages for
/// it come through its outbox. `tokio::select!` waits on both at once and
/// runs whichever is ready first.
async fn run(relay: Arc<Relay>, room_id: String, role: Role, mut socket: WebSocket) {
    let (outbox, mut inbox) = mpsc::channel::<Message>(QUEUE);
    let Some(connection) = relay.join(&room_id, role, outbox) else {
        let _ = socket.send(close(CLOSE_ENDED, "session ended")).await;
        return;
    };
    let rate = if role == Role::Operator {
        OPERATOR_RATE
    } else {
        DEVICE_RATE
    };
    let mut window = Instant::now();
    let mut count = 0u32;
    loop {
        tokio::select! {
            incoming = socket.recv() => {
                let Some(Ok(message)) = incoming else { break };
                match message {
                    Message::Text(text) => {
                        // A simple one-second window: messages over the rate are dropped.
                        if window.elapsed() >= Duration::from_secs(1) {
                            window = Instant::now();
                            count = 0;
                        }
                        count += 1;
                        if count <= rate {
                            relay.deliver(&room_id, role, text);
                        }
                    }
                    Message::Close(_) => break,
                    // Binary is not used; ping and pong are answered by the library.
                    _ => {}
                }
            }
            outgoing = inbox.recv() => {
                let Some(message) = outgoing else { break };
                let closing = matches!(message, Message::Close(_));
                if socket.send(message).await.is_err() || closing {
                    break;
                }
            }
        }
    }
    relay.leave(&room_id, connection);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_by_role_and_type() {
        let state = r#"{"type":"state","seq":1}"#;
        assert_eq!(route(Role::Operator, state), Route::Devices);
        assert_eq!(
            route(Role::Display, r#"{"type":"heartbeat"}"#),
            Route::Operator
        );
        assert_eq!(
            route(Role::Remote, r#"{"type":"cmd","action":"next"}"#),
            Route::Operator
        );
        assert_eq!(
            route(Role::Display, r#"{"type":"cmd","action":"next"}"#),
            Route::Drop
        );
        assert_eq!(route(Role::Remote, "not json"), Route::Drop);
        assert_eq!(route(Role::Operator, r#"{"no":"type"}"#), Route::Drop);
    }

    #[test]
    fn offers_carry_the_true_role() {
        let lie =
            Utf8Bytes::from_static(r#"{"type":"rtc-offer","from":"d1","role":"remote","sdp":"x"}"#);
        let stamped = stamp_role(Role::Display, lie);
        let value: serde_json::Value = serde_json::from_str(stamped.as_str()).unwrap();
        assert_eq!(value["role"], "display");
        assert_eq!(value["sdp"], "x");
        let other = Utf8Bytes::from_static(r#"{"type":"heartbeat","role":"remote"}"#);
        assert_eq!(stamp_role(Role::Display, other.clone()), other);
    }

    #[test]
    fn codes_are_readable_and_forgiving() {
        let code = new_code();
        assert_eq!(code.len(), CODE_LENGTH);
        assert!(code.bytes().all(|b| CODE_LETTERS.contains(&b)));
        assert_eq!(normalize_code(" ab-c 2d3 "), "ABC2D3");
    }

    #[test]
    fn rooms_have_limits_and_end() {
        let relay = Relay::new(6);
        let keys: Vec<RoomKeys> = (0..5)
            .map(|_| relay.create("ip:a", None).unwrap())
            .collect();
        assert!(matches!(
            relay.create("ip:a", None),
            Err(ApiError::TooManyAttempts { .. })
        ));
        relay.create("ip:b", None).unwrap();
        assert!(
            matches!(relay.create("ip:c", None), Err(ApiError::Busy)),
            "server-wide cap"
        );

        let first = &keys[0];
        assert_eq!(
            relay.find(&first.display_code).map(|f| f.1),
            Some(Role::Display)
        );
        assert_eq!(
            relay.find(&first.remote_code.to_lowercase()).map(|f| f.1),
            Some(Role::Remote)
        );
        assert_eq!(
            relay.find(&first.operator_token).map(|f| f.1),
            Some(Role::Operator)
        );
        assert!(relay.find("NOPE22").is_none());

        // A room nobody joined ends after the grace period; so does an old one.
        let later = Instant::now() + OPERATOR_GRACE + Duration::from_secs(1);
        assert_eq!(relay.sweep(later), 6);
        assert!(relay.find(&first.display_code).is_none());
        assert_eq!(
            relay.counts(),
            Counts {
                rooms: 0,
                connections: 0
            }
        );
    }

    #[test]
    fn devices_wait_for_the_operator_and_are_counted() {
        let relay = Relay::new(10);
        let keys = relay.create("ip:a", None).unwrap();
        let (room, _) = relay.find(&keys.operator_token).unwrap();
        let (op_tx, mut op_rx) = mpsc::channel(8);
        let (d_tx, mut d_rx) = mpsc::channel(8);
        let op = relay.join(&room, Role::Operator, op_tx).unwrap();
        relay.join(&room, Role::Display, d_tx).unwrap();
        assert_eq!(
            relay.counts(),
            Counts {
                rooms: 1,
                connections: 2
            }
        );

        relay.deliver(
            &room,
            Role::Operator,
            Utf8Bytes::from_static(r#"{"type":"state"}"#),
        );
        assert!(matches!(d_rx.try_recv(), Ok(Message::Text(t)) if t.as_str().contains("state")));
        relay.deliver(
            &room,
            Role::Display,
            Utf8Bytes::from_static(r#"{"type":"hello"}"#),
        );
        assert!(matches!(op_rx.try_recv(), Ok(Message::Text(_))));
        relay.deliver(
            &room,
            Role::Display,
            Utf8Bytes::from_static(r#"{"type":"cmd"}"#),
        );
        assert!(op_rx.try_recv().is_err(), "a display's cmd is dropped");

        // The operator leaves: the room stays for the grace period.
        relay.leave(&room, op);
        assert_eq!(relay.sweep(Instant::now()), 0);
        assert_eq!(
            relay.sweep(Instant::now() + OPERATOR_GRACE + Duration::from_secs(1)),
            1
        );
        assert!(matches!(d_rx.try_recv(), Ok(Message::Close(Some(f))) if f.code == CLOSE_ENDED));
    }
}

#[cfg(test)]
#[path = "relay_tests.rs"]
mod relay_tests;
