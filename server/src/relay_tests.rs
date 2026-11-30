//! The relay over real WebSockets: a server on a local port, and an
//! operator, a display, and a remote as clients.

use std::net::SocketAddr;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

use crate::app::{AppState, router};
use crate::db::Db;

type Client = WebSocketStream<MaybeTlsStream<TcpStream>>;

async fn start() -> (SocketAddr, AppState) {
    let db = Db::open_in_memory().unwrap();
    let state = AppState::new(db, false, std::env::temp_dir());
    let app = router(state.clone(), std::path::Path::new("no-static-files"));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });
    (addr, state)
}

async fn join(addr: SocketAddr, key: &str) -> Client {
    connect_async(format!("ws://{addr}/ws/session/{key}"))
        .await
        .unwrap()
        .0
}

/// The next text message, or None if nothing comes within a moment.
async fn next_text(client: &mut Client) -> Option<String> {
    match tokio::time::timeout(Duration::from_millis(500), client.next()).await {
        Ok(Some(Ok(Message::Text(text)))) => Some(text.to_string()),
        _ => None,
    }
}

#[tokio::test]
async fn messages_go_where_their_role_allows() {
    let (addr, state) = start().await;
    let keys = state.relay.create("ip:test", None).unwrap();
    let mut operator = join(addr, &keys.operator_token).await;
    // Codes work in any case.
    let mut display = join(addr, &keys.display_code.to_lowercase()).await;
    let mut remote = join(addr, &keys.remote_code).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(state.relay.counts().connections, 3);

    // The operator's state reaches every device.
    let live = r#"{"type":"state","session":"s","seq":1}"#;
    operator.send(Message::text(live)).await.unwrap();
    assert_eq!(next_text(&mut display).await.as_deref(), Some(live));
    assert_eq!(next_text(&mut remote).await.as_deref(), Some(live));

    // A display may not control; a remote may. Devices never hear each other.
    display
        .send(Message::text(r#"{"type":"cmd","action":"next"}"#))
        .await
        .unwrap();
    display
        .send(Message::text(
            r#"{"type":"heartbeat","role":"display","id":"d1"}"#,
        ))
        .await
        .unwrap();
    assert!(
        next_text(&mut operator)
            .await
            .unwrap()
            .contains("heartbeat")
    );
    remote
        .send(Message::text(r#"{"type":"cmd","action":"next"}"#))
        .await
        .unwrap();
    assert!(next_text(&mut operator).await.unwrap().contains("cmd"));
    assert_eq!(next_text(&mut display).await, None);

    // The operator reloads: devices stay, and the new connection takes over.
    operator.close(None).await.unwrap();
    let mut operator = join(addr, &keys.operator_token).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    operator.send(Message::text(live)).await.unwrap();
    assert_eq!(next_text(&mut display).await.as_deref(), Some(live));

    // Stop sharing: devices are told the session ended (close code 4000).
    assert!(state.relay.end(&keys.operator_token));
    let closed = tokio::time::timeout(Duration::from_secs(1), display.next())
        .await
        .unwrap();
    assert!(matches!(closed, Some(Ok(Message::Close(Some(f)))) if u16::from(f.code) == 4000));
}

#[tokio::test]
async fn unknown_codes_are_refused() {
    let (addr, _) = start().await;
    let refused = connect_async(format!("ws://{addr}/ws/session/NOPE22")).await;
    assert!(refused.is_err());
}
