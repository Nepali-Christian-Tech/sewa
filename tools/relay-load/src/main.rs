//! Load check for the live relay (task 1c-06).
//!
//! Opens many rooms, each with an operator and some screens, all on the
//! relay at once, and keeps them idle the way a real service is: the
//! operator pings every 2 seconds and sends a slide every 5; screens
//! answer pings with a heartbeat. It reports how many connections were
//! made, how many failed or dropped, and how long slides took to arrive.
//!
//! `--followers N` (task 2d-03) adds N phones per room following along
//! with the room's follow code: they only listen, and the operator sends
//! them a `follow` message with each slide.
//!
//! Run it on the server itself, against the server's own port (no TLS):
//!
//! ```text
//! WEBPRESENT_ROOMS_PER_ADDRESS=100000 webpresent        # in one terminal
//! relay-load --addr 127.0.0.1:8787 --rooms 200 --devices 20 --seconds 60
//! relay-load --rooms 10 --devices 5 --followers 200 --seconds 60   # with phones
//! # (more than 5000 phones in all also needs WEBPRESENT_MAX_FOLLOWERS)
//! ```
//!
//! While it runs, watch the server's memory and CPU (`top`, or
//! `/api/health` for the room and connection counts).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use futures_util::{SinkExt, StreamExt};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

struct Options {
    addr: String,
    rooms: usize,
    devices: usize,
    followers: usize,
    seconds: u64,
}

fn options() -> Result<Options> {
    let mut o = Options {
        addr: "127.0.0.1:8787".into(),
        rooms: 50,
        devices: 20,
        followers: 0,
        seconds: 30,
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    for pair in args.chunks(2) {
        let [name, value] = pair else {
            bail!(
                "usage: relay-load [--addr host:port] [--rooms N] [--devices M] [--followers F] [--seconds S]"
            );
        };
        match name.as_str() {
            "--addr" => o.addr = value.clone(),
            "--rooms" => o.rooms = value.parse().context("--rooms")?,
            "--devices" => o.devices = value.parse().context("--devices")?,
            "--followers" => o.followers = value.parse().context("--followers")?,
            "--seconds" => o.seconds = value.parse().context("--seconds")?,
            other => bail!("unknown option {other}"),
        }
    }
    Ok(o)
}

/// `POST /api/rooms` over plain HTTP/1.1 (the tool talks to the server's
/// own port, so no TLS and no HTTP library is needed).
async fn create_room(addr: &str) -> Result<(String, String, String)> {
    let mut stream = TcpStream::connect(addr).await?;
    let request = format!(
        "POST /api/rooms HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}"
    );
    stream.write_all(request.as_bytes()).await?;
    let mut response = String::new();
    stream.read_to_string(&mut response).await?;
    let body = response.split("\r\n\r\n").nth(1).unwrap_or_default();
    if !response.starts_with("HTTP/1.1 201") {
        bail!(
            "room not made: {}",
            response.lines().next().unwrap_or_default()
        );
    }
    let keys: serde_json::Value = serde_json::from_str(body).context("room reply")?;
    Ok((
        keys["operatorToken"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        keys["displayCode"].as_str().unwrap_or_default().to_string(),
        keys["followCode"].as_str().unwrap_or_default().to_string(),
    ))
}

#[derive(Default)]
struct Stats {
    connected: AtomicU64,
    failed: AtomicU64,
    dropped: AtomicU64,
    slides: AtomicU64,
    /// Delivery times in microseconds, for percentiles at the end.
    delays: Mutex<Vec<u64>>,
    /// The same for phones following along (task 2d-03).
    follow_connected: AtomicU64,
    follow_slides: AtomicU64,
    follow_delays: Mutex<Vec<u64>>,
}

/// Microseconds since the tool started: the same clock for every task,
/// so a slide's delay is "received at" minus "sent at".
fn now_us(start: Instant) -> u64 {
    start.elapsed().as_micros() as u64
}

async fn operator(addr: String, token: String, start: Instant, until: Instant, stats: Arc<Stats>) {
    let Ok((mut ws, _)) = connect_async(format!("ws://{addr}/ws/session/{token}")).await else {
        stats.failed.fetch_add(1, Ordering::Relaxed);
        return;
    };
    stats.connected.fetch_add(1, Ordering::Relaxed);
    let mut seq = 0u64;
    let mut ping = tokio::time::interval(Duration::from_secs(2));
    let mut slide = tokio::time::interval(Duration::from_secs(5));
    while Instant::now() < until {
        tokio::select! {
            _ = ping.tick() => {
                if ws.send(Message::text(r#"{"type":"ping"}"#)).await.is_err() { break; }
            }
            _ = slide.tick() => {
                seq += 1;
                // A slide of a realistic size: two lines of Devanagari.
                let state = serde_json::json!({
                    "type": "state", "session": "load", "seq": seq, "hide": "none",
                    "slide": { "kind": "song", "lines": ["नमूना पहिलो पङ्क्ति यहाँ छ", "नमूना दोस्रो पङ्क्ति यहाँ छ"], "roman": null, "reference": null },
                    "next": null, "background": { "type": "color", "value": "#16233f" }, "textScale": 1, "message": null,
                    "sentAt": now_us(start),
                });
                if ws.send(Message::text(state.to_string())).await.is_err() { break; }
                // The phones' copy (task 2d-03): the words only.
                let follow = serde_json::json!({
                    "type": "follow", "hide": "none", "title": "नमूना",
                    "slide": { "kind": "song", "lines": ["नमूना पहिलो पङ्क्ति यहाँ छ", "नमूना दोस्रो पङ्क्ति यहाँ छ"], "roman": null, "reference": null },
                    "sentAt": now_us(start),
                });
                if ws.send(Message::text(follow.to_string())).await.is_err() { break; }
            }
            incoming = ws.next() => {
                if !matches!(incoming, Some(Ok(_))) { break; }
            }
        }
    }
    if Instant::now() < until {
        stats.dropped.fetch_add(1, Ordering::Relaxed);
    }
    let _ = ws.close(None).await;
}

async fn screen(
    addr: String,
    code: String,
    id: String,
    start: Instant,
    until: Instant,
    stats: Arc<Stats>,
) {
    let Ok((mut ws, _)) = connect_async(format!("ws://{addr}/ws/session/{code}")).await else {
        stats.failed.fetch_add(1, Ordering::Relaxed);
        return;
    };
    stats.connected.fetch_add(1, Ordering::Relaxed);
    let hello = format!(r#"{{"type":"hello","role":"display","id":"{id}"}}"#);
    let heartbeat = format!(r#"{{"type":"heartbeat","role":"display","id":"{id}"}}"#);
    let _ = ws.send(Message::text(hello)).await;
    let mut local = Vec::new();
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        match tokio::time::timeout(left, ws.next()).await {
            Err(_) => break, // time is up
            Ok(Some(Ok(Message::Text(text)))) => {
                let Ok(value) = serde_json::from_str::<serde_json::Value>(text.as_str()) else {
                    continue;
                };
                match value["type"].as_str() {
                    Some("ping") => {
                        if ws.send(Message::text(heartbeat.clone())).await.is_err() {
                            break;
                        }
                    }
                    Some("state") => {
                        if let Some(sent) = value["sentAt"].as_u64() {
                            local.push(now_us(start).saturating_sub(sent));
                        }
                    }
                    _ => {}
                }
            }
            Ok(Some(Ok(_))) => {}
            _ => {
                stats.dropped.fetch_add(1, Ordering::Relaxed);
                break;
            }
        }
    }
    stats
        .slides
        .fetch_add(local.len() as u64, Ordering::Relaxed);
    stats.delays.lock().await.extend(local);
    let _ = ws.close(None).await;
}

/// A phone following along (task 2d-03): it only listens.
async fn follower(addr: String, code: String, start: Instant, until: Instant, stats: Arc<Stats>) {
    let Ok((mut ws, _)) = connect_async(format!("ws://{addr}/ws/session/{code}")).await else {
        stats.failed.fetch_add(1, Ordering::Relaxed);
        return;
    };
    stats.connected.fetch_add(1, Ordering::Relaxed);
    stats.follow_connected.fetch_add(1, Ordering::Relaxed);
    let mut local = Vec::new();
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        match tokio::time::timeout(left, ws.next()).await {
            Err(_) => break,
            Ok(Some(Ok(Message::Text(text)))) => {
                let Ok(value) = serde_json::from_str::<serde_json::Value>(text.as_str()) else {
                    continue;
                };
                if value["type"] == "follow"
                    && let Some(sent) = value["sentAt"].as_u64()
                {
                    local.push(now_us(start).saturating_sub(sent));
                }
            }
            Ok(Some(Ok(_))) => {}
            _ => {
                stats.dropped.fetch_add(1, Ordering::Relaxed);
                break;
            }
        }
    }
    stats
        .follow_slides
        .fetch_add(local.len() as u64, Ordering::Relaxed);
    stats.follow_delays.lock().await.extend(local);
    let _ = ws.close(None).await;
}

fn percentile(sorted: &[u64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[index] as f64 / 1000.0
}

#[tokio::main]
async fn main() -> Result<()> {
    let o = options()?;
    let start = Instant::now();
    println!(
        "making {} rooms with {} screens and {} phones each ({} connections)",
        o.rooms,
        o.devices,
        o.followers,
        o.rooms * (o.devices + o.followers + 1)
    );
    let mut rooms = Vec::with_capacity(o.rooms);
    for i in 0..o.rooms {
        rooms.push(
            create_room(&o.addr)
                .await
                .with_context(|| format!("room {i}"))?,
        );
    }

    // Everyone connects within the first few seconds, then all stay until `until`.
    let until = Instant::now() + Duration::from_secs(o.seconds);
    let stats = Arc::new(Stats::default());
    let mut tasks = Vec::new();
    for (r, (token, code, follow_code)) in rooms.into_iter().enumerate() {
        tasks.push(tokio::spawn(operator(
            o.addr.clone(),
            token,
            start,
            until,
            stats.clone(),
        )));
        for d in 0..o.devices {
            tasks.push(tokio::spawn(screen(
                o.addr.clone(),
                code.clone(),
                format!("r{r}d{d}"),
                start,
                until,
                stats.clone(),
            )));
        }
        for _ in 0..o.followers {
            tasks.push(tokio::spawn(follower(
                o.addr.clone(),
                follow_code.clone(),
                start,
                until,
                stats.clone(),
            )));
        }
        // A short pause per room, so connections arrive as a burst, not all in one instant.
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let connect_time = start.elapsed();
    for task in tasks {
        let _ = task.await;
    }

    let mut delays = stats.delays.lock().await.clone();
    delays.sort_unstable();
    println!(
        "connections made: {}",
        stats.connected.load(Ordering::Relaxed)
    );
    println!(
        "failed to connect: {}",
        stats.failed.load(Ordering::Relaxed)
    );
    println!(
        "dropped early:    {}",
        stats.dropped.load(Ordering::Relaxed)
    );
    println!("slides received:  {}", stats.slides.load(Ordering::Relaxed));
    println!(
        "slide delay ms:   p50 {:.1}  p95 {:.1}  p99 {:.1}  max {:.1}",
        percentile(&delays, 0.5),
        percentile(&delays, 0.95),
        percentile(&delays, 0.99),
        percentile(&delays, 1.0)
    );
    if o.followers > 0 {
        let mut follow = stats.follow_delays.lock().await.clone();
        follow.sort_unstable();
        println!(
            "phones connected: {}",
            stats.follow_connected.load(Ordering::Relaxed)
        );
        println!(
            "phone slides:     {}",
            stats.follow_slides.load(Ordering::Relaxed)
        );
        println!(
            "phone delay ms:   p50 {:.1}  p95 {:.1}  p99 {:.1}  max {:.1}",
            percentile(&follow, 0.5),
            percentile(&follow, 0.95),
            percentile(&follow, 0.99),
            percentile(&follow, 1.0)
        );
    }
    println!("all started within {:.1} s", connect_time.as_secs_f64());
    Ok(())
}
