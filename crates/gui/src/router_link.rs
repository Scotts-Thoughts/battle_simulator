//! The running XP router's way in: a small HTTP server on 127.0.0.1, up while the main window is
//! open. The router asks `GET /status` every couple of seconds to know the app is there (its
//! **Send to Battle Simulator** button shows only then), and posts your Pokémon before the
//! selected event to `POST /pokemon` (`route::sent`), which `app/sent_ui.rs` puts on 2 Configure.
//!
//! Web pages can't use it: it answers only to the host names 127.0.0.1 and localhost, refuses any
//! request with an `Origin`, takes only JSON, and sends no CORS headers.

use route::sent::Sent;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

/// The router looks for the app here (its `battle_sim.rs`). 30158 to 30161 are Super Shuckie's, the
/// overlay's and the router's own.
pub const PORT: u16 = 30162;

const MAX_HEAD: u64 = 16 * 1024;
const MAX_BODY: usize = 64 * 1024;

/// What the app says back about a Pokémon it was sent.
#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    /// It is in the loaded battle; otherwise it waits for one it fits.
    pub applied: bool,
    pub message: String,
}

/// A Pokémon from the router, and where its answer goes.
pub struct Incoming {
    pub sent: Sent,
    pub reply: Sender<Reply>,
}

/// Listen on `port` from a thread of its own; `ctx` is woken for each Pokémon. While another copy
/// of the app has the port, this one keeps trying, so it takes over when that one closes.
pub fn start(port: u16, ctx: egui::Context) -> Receiver<Incoming> {
    let (tx, rx) = channel();
    let _ = std::thread::Builder::new().name("router-link".into()).spawn(move || {
        let listener = loop {
            match TcpListener::bind(("127.0.0.1", port)) {
                Ok(l) => break l,
                Err(_) => std::thread::sleep(Duration::from_secs(2)),
            }
        };
        serve(listener, tx, ctx);
    });
    rx
}

pub fn serve(listener: TcpListener, tx: Sender<Incoming>, ctx: egui::Context) {
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            std::thread::sleep(Duration::from_millis(250));
            continue;
        };
        let (tx, ctx) = (tx.clone(), ctx.clone());
        let _ = std::thread::Builder::new().name("router-request".into()).spawn(move || {
            let _ = handle(stream, &tx, &ctx);
        });
    }
}

#[derive(Debug, PartialEq)]
enum Request {
    Status,
    Pokemon,
    Refused(&'static str, &'static str),
}

/// What a request asks for, from its first line and headers.
fn request(line: &str, headers: &[(String, String)]) -> Request {
    let mut parts = line.split_whitespace();
    let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let header = |name: &str| headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.to_ascii_lowercase());
    let host = header("host").unwrap_or_default();
    let host = host.split(':').next().unwrap_or("");
    if host != "127.0.0.1" && host != "localhost" {
        return Request::Refused("403 Forbidden", "bad host");
    }
    if header("origin").is_some() || header("sec-fetch-site").is_some_and(|s| s != "none") {
        return Request::Refused("403 Forbidden", "not for web pages");
    }
    match (method, path) {
        ("GET", "/status") => Request::Status,
        ("POST", "/pokemon") if header("content-type").is_some_and(|c| c.starts_with("application/json")) => Request::Pokemon,
        ("POST", "/pokemon") => Request::Refused("415 Unsupported Media Type", "send JSON"),
        (_, "/status" | "/pokemon") => Request::Refused("405 Method Not Allowed", "GET /status or POST /pokemon"),
        _ => Request::Refused("404 Not Found", "not found"),
    }
}

fn handle(stream: TcpStream, tx: &Sender<Incoming>, ctx: &egui::Context) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    stream.set_write_timeout(Some(Duration::from_secs(3)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut head = reader.by_ref().take(MAX_HEAD);
    let mut line = String::new();
    head.read_line(&mut line)?;
    let mut headers = Vec::new();
    loop {
        let mut l = String::new();
        if head.read_line(&mut l)? == 0 || l.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            headers.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    let (status, body) = match request(&line, &headers) {
        Request::Status => ("200 OK", json!({ "app": "battlesim", "version": env!("CARGO_PKG_VERSION"), "generations": [1, 2, 3, 4] })),
        Request::Refused(status, why) => (status, json!({ "ok": false, "message": why })),
        Request::Pokemon => {
            let length = headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("content-length")).and_then(|(_, v)| v.parse::<usize>().ok()).unwrap_or(0);
            if length > MAX_BODY {
                ("413 Payload Too Large", json!({ "ok": false, "message": "too long" }))
            } else {
                let mut body = vec![0; length];
                reader.read_exact(&mut body)?;
                take(&body, tx, ctx)
            }
        }
    };
    let body = body.to_string();
    let mut out = stream;
    write!(out, "HTTP/1.1 {status}\r\nContent-Type: application/json; charset=utf-8\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}", body.len())?;
    out.flush()
}

/// Hand a posted Pokémon to the app and wait a moment for what it says.
fn take(body: &[u8], tx: &Sender<Incoming>, ctx: &egui::Context) -> (&'static str, Value) {
    let sent = match Sent::parse(body) {
        Ok(s) => s,
        Err(e) => return ("400 Bad Request", json!({ "ok": false, "message": format!("{e:#}") })),
    };
    let (reply, answer) = channel();
    if tx.send(Incoming { sent, reply }).is_err() {
        return ("503 Service Unavailable", json!({ "ok": false, "message": "Battle Simulator is closing" }));
    }
    ctx.request_repaint();
    // An open file dialog holds the window up: the Pokémon goes in once it closes.
    let r = answer.recv_timeout(Duration::from_secs(2)).unwrap_or(Reply { applied: false, message: "Battle Simulator is busy (a file dialog open?) and takes it after".into() });
    ("200 OK", json!({ "ok": true, "applied": r.applied, "message": r.message }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn only_local_programs_get_in() {
        let json = ("Content-Type", "application/json");
        assert_eq!(request("GET /status HTTP/1.1", &h(&[("Host", "127.0.0.1:30162")])), Request::Status);
        assert_eq!(request("POST /pokemon HTTP/1.1", &h(&[("host", "localhost"), json])), Request::Pokemon);
        let refused = |line: &str, headers: &[(&str, &str)]| matches!(request(line, &h(headers)), Request::Refused(..));
        assert!(refused("GET /status HTTP/1.1", &[]));
        assert!(refused("GET /status HTTP/1.1", &[("Host", "evil.example:30162")]));
        assert!(refused("POST /pokemon HTTP/1.1", &[("Host", "127.0.0.1"), json, ("Origin", "https://evil.example")]));
        assert!(refused("POST /pokemon HTTP/1.1", &[("Host", "127.0.0.1"), json, ("Sec-Fetch-Site", "cross-site")]));
        assert!(refused("POST /pokemon HTTP/1.1", &[("Host", "127.0.0.1"), ("Content-Type", "text/plain")]));
        assert!(refused("GET /pokemon HTTP/1.1", &[("Host", "127.0.0.1")]));
        assert!(refused("GET /other HTTP/1.1", &[("Host", "127.0.0.1")]));
    }
}
