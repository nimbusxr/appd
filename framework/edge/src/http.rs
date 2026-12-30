//! The front of an edge host: one HTTP listener for any number of nodes.
//!
//!   /{app}/{scope}/...               a business request to the node named "default"
//!   /@{node}/{app}/{scope}/...       the same, to a node by name
//!   .../{scope}/_watch               a WebSocket that says when what a client shows is stale
//!
//!   /_edge/nodes/{node}[/{what}]     what is asked of a node itself: front.rs
//!
//!   GET  /_mesh/{node}               who the node is, for a node about to say something to it
//!   POST /_mesh/{node}               what another node says to it: signed, see node.rs
//!
//! It listens on the loopback address, for whoever is at the machine: a node is looked after from there
//! (`front::stranger`). An app that carries a node inside it talks to it there exactly as it would talk to
//! the origin, and is the only one that is answered: each of its requests carries a word that nobody else
//! knows.
use crate::follows;
use crate::front;
use crate::listen::{listen, Asked, Said};
use crate::node::{Config, Incoming, Node};
use crate::runtime::Response;
use crate::sign;
use appd_core::follows::FOLLOWS;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::Write;
use std::net::TcpStream;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tungstenite::protocol::Role;
use tungstenite::{Message, WebSocket};

/// The stack of a thread that may run components.
pub const STACK: usize = 32 * 1024 * 1024;
/// A component calling a component calling a component is nested calls on one thread's stack: this is given room
/// for the deepest the runtime allows, which is gone afterwards.
pub(crate) fn with_room<T: Send>(work: impl FnOnce() -> T + Send) -> Option<T> {
    std::thread::scope(|scope| std::thread::Builder::new().stack_size(STACK).spawn_scoped(scope, work).ok()?.join().ok())
}

pub struct Edge {
    nodes: Mutex<HashMap<String, Arc<Node>>>,
    /// Where nodes keep their databases; in memory when there is none.
    data: Option<String>,
    /// What a request says to be answered, where only the app that this runs inside of is (ffi.rs).
    word: Option<String>,
}
/// How many things that wait for systems outside an enrolled node does at the same time (`Node::errands`).
const ERRANDS: usize = 3;
/// The header it is in.
pub const WORD: &str = "x-appd-word";

impl Edge {
    pub fn new(data: Option<String>, word: Option<String>) -> Arc<Edge> {
        Arc::new(Edge { nodes: Mutex::new(HashMap::new()), data, word })
    }

    /// What the nodes remember of what components said goes.
    pub fn forget(&self) {
        self.nodes.lock().unwrap().values().for_each(|node| node.forget());
    }
    /// Enrol a node, or return the one of that name. A node keeps catching up in the
    /// background for as long as the program runs.
    pub fn enrol(&self, name: &str, config: Config) -> Result<Arc<Node>, String> {
        if let Some(node) = self.nodes.lock().unwrap().get(name) {
            return Ok(node.clone());
        }
        let node = Node::open(name, config, self.data.as_deref())?;
        self.nodes.lock().unwrap().insert(name.to_string(), node.clone());
        let (background, beside) = (node.clone(), node.clone());
        let _ = std::thread::Builder::new().stack_size(STACK).spawn(move || loop {
            std::thread::sleep(Duration::from_millis(400));
            background.tick();
        });
        let _ = std::thread::Builder::new().stack_size(STACK).spawn(move || loop {
            std::thread::sleep(Duration::from_secs(1));
            beside.tells();
        });
        // Nobody's own device asks for others, or does by itself what an origin does.
        for _ in 0..if node.config.enrolled() { ERRANDS } else { usize::from(node.config.on_its_own()) } {
            let outward = node.clone();
            let _ = std::thread::Builder::new().stack_size(STACK).spawn(move || loop {
                std::thread::sleep(Duration::from_millis(400));
                outward.errands();
            });
        }
        Ok(node)
    }

    fn node(&self, name: &str) -> Option<Arc<Node>> {
        self.nodes.lock().unwrap().get(name).cloned()
    }

    /// Listen until the program ends. Returns the port once it is listening.
    pub fn listen(self: &Arc<Self>, address: &str) -> Result<u16, String> {
        let edge = self.clone();
        listen(address, move |asked| match with_room(|| edge.answer(asked)) {
            Some(Said::Answer(answer)) => Said::Answer(answer.shown()),
            Some(taken) => taken,
            None => Said::Answer(Response::error(500, "FAILED", "this node could not do that").shown()),
        })
    }

    fn answer(&self, asked: Asked) -> Said {
        let Asked { method, url, mut headers, body } = asked;
        // It goes no further than this, whoever says it.
        let said: Vec<String> = headers.extract_if(.., |(name, _)| name.eq_ignore_ascii_case(WORD)).map(|(_, word)| word).collect();
        let sum = |word: &str| sign::sha256hex(word.as_bytes());
        if self.word.as_deref().is_some_and(|word| !matches!(&said[..], [one] if sum(one) == sum(word))) {
            return Said::Answer(Response::error(403, "NOT_THIS_APP", "only the app that this node runs in is answered here"));
        }
        let (path, query) = url.split_once('?').map(|(p, q)| (p.to_string(), q.to_string())).unwrap_or((url, String::new()));
        let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        if parts.first() == Some(&"_health") {
            return Said::Answer(Response::json(200, &json!({ "ok": true })));
        }
        // (Whoever said the word is the app itself. No page can say it.)
        if let Some(no) = front::stranger(&method, &path, &headers).filter(|_| self.word.is_none()) {
            return Said::Answer(no);
        }
        if parts.first() == Some(&"_edge") {
            return Said::Answer(self.control(&method, &parts[1..], &body));
        }
        if parts.first() == Some(&"_mesh") {
            let Some(node) = parts.get(1).and_then(|name| self.node(name)) else {
                return Said::Answer(Response::error(404, "NO_NODE", "no such node is enrolled here"));
            };
            return Said::Answer(front::mesh(&node, &method, &body));
        }
        // Which node: "/@name/..." names one, anything else is for "default".
        let (name, path) = match parts.first().and_then(|p| p.strip_prefix('@')) {
            Some(name) => (name.to_string(), format!("/{}", parts[1..].join("/"))),
            None => ("default".to_string(), path.clone()),
        };
        let Some(node) = self.node(&name) else {
            return Said::Answer(Response::error(404, "NO_NODE", format!("no node \"{name}\" is enrolled here")));
        };
        if path.ends_with("/_watch") {
            return watch(node, path, &headers);
        }
        let incoming = Incoming { method, path, query, headers, body };
        let answer = node.handle(&incoming);
        if incoming.method == "GET" && answer.headers.iter().any(|(name, _)| name == FOLLOWS) {
            return follows::goes_on(node, incoming, answer);
        }
        Said::Answer(answer)
    }

    fn control(&self, method: &str, p: &[&str], body: &[u8]) -> Response {
        let said: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
        if p.first() != Some(&"nodes") || p.len() < 2 {
            return Response::error(404, "NOT_FOUND", "use /_edge/nodes/{node}");
        }
        // The app is one person's at a time, and the device may be used by several.
        if self.word.is_some() && p.get(2) == Some(&"outbox") {
            return Response::error(403, "NOT_THE_APPS", "an app asks for what its own person did here, at /{app}/{scope}/_changes");
        }
        let name = p[1];
        if p.len() == 2 && method == "PUT" {
            // (Which systems outside a machine asks, and with which keys, is in a file on it, if at all.)
            if !said["outside"].is_null() {
                return Response::error(400, "BAD_NODE", "which systems outside a node asks by itself, and with which keys, is set by no request");
            }
            let config = match front::config(&said) {
                Ok(config) => config,
                Err(message) => return Response::error(400, "BAD_NODE", message),
            };
            return match self.enrol(name, config) {
                Ok(node) => front::control(&node, method, None, &said),
                Err(message) => Response::error(409, "NO_NODE", message),
            };
        }
        let Some(node) = self.node(name) else {
            return Response::error(404, "NO_NODE", format!("no node \"{name}\" is enrolled here"));
        };
        front::control(&node, method, p.get(2).copied(), &said)
    }
}

/// A client's watch.
fn watch(node: Arc<Node>, path: String, headers: &[(String, String)]) -> Said {
    let Some(key) = headers.iter().find(|(n, _)| n.eq_ignore_ascii_case("sec-websocket-key")).map(|(_, key)| key) else {
        return Said::Answer(Response::error(426, "UPGRADE", "a watch is a WebSocket"));
    };
    let accept = tungstenite::handshake::derive_accept_key(key.as_bytes());
    Said::Taken(Box::new(move |mut stream| {
        let over = format!("HTTP/1.1 101 Switching Protocols\r\nconnection: upgrade\r\nupgrade: websocket\r\nsec-websocket-accept: {accept}\r\n\r\n");
        if stream.write_all(over.as_bytes()).is_ok() {
            watched(node, path, WebSocket::from_raw_socket(stream, Role::Server, None));
        }
    }))
}

/// What whoever has something open here is told, line by line, for as long as they keep this.
pub(crate) struct Hears {
    pub(crate) lines: Receiver<String>,
    _there: Arc<()>,
}
/// While the origin can be reached, what the origin says is passed on, so a change made anywhere reaches them as
/// before. The node adds its own word whenever something changed here, or the link did: "everything you show may be
/// stale". They are told an id to read with, too, whether the origin has one or not. `path`: where it has its watch.
pub(crate) fn hears(node: &Arc<Node>, path: String) -> Hears {
    let (tx, lines) = channel::<String>();
    node.watch(tx.clone());

    // The origin's own watch, passed on for as long as it can be reached.
    let (relay, _there) = (node.clone(), Arc::new(()));
    let there = Arc::downgrade(&_there);
    std::thread::spawn(move || {
        let mut told_local = false;
        while there.strong_count() > 0 {
            if relay.reaches() {
                if let Ok(mut origin) = relay.watches(&path, Duration::from_millis(400)) {
                    told_local = false;
                    loop {
                        match origin.read() {
                            Ok(Message::Text(text)) => {
                                if tx.send(text.to_string()).is_err() {
                                    return;
                                }
                            }
                            Ok(Message::Close(_)) => break,
                            Ok(_) => {}
                            Err(tungstenite::Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
                            Err(_) => break,
                        }
                        if !relay.reaches() || there.strong_count() == 0 {
                            break;
                        }
                    }
                }
            }
            // No origin to hear from: the client still needs an id to read with.
            if !told_local {
                told_local = true;
                if tx.send(json!({ "watch": format!("node-{}", sign::uuid()) }).to_string()).is_err() {
                    return;
                }
            }
            std::thread::sleep(Duration::from_millis(400));
        }
    });
    Hears { lines, _there }
}

fn watched(node: Arc<Node>, path: String, mut socket: WebSocket<TcpStream>) {
    let hears = hears(&node, path);
    loop {
        let sent = match hears.lines.recv_timeout(Duration::from_secs(15)) {
            Ok(text) => socket.send(Message::Text(text.into())),
            Err(RecvTimeoutError::Timeout) => socket.send(Message::Ping(Vec::new().into())),
            Err(RecvTimeoutError::Disconnected) => break,
        };
        if sent.is_err() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::net::TcpListener;

    /// The status of the answer to a request that says these words.
    fn ask(port: u16, path: &str, words: &[&str]) -> String {
        let mut to = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let said: String = words.iter().map(|word| format!("X-Appd-Word: {word}\r\n")).collect();
        write!(to, "GET {path} HTTP/1.1\r\nhost: 127.0.0.1:{port}\r\n{said}connection: close\r\n\r\n").unwrap();
        let mut text = String::new();
        let _ = to.read_to_string(&mut text);
        text.split(' ').nth(1).unwrap_or_default().to_string()
    }

    #[test]
    fn only_the_app_that_a_node_runs_in_is_answered_and_its_word_goes_no_further() {
        // An origin that writes down what it hears.
        let (origin, heard) = (TcpListener::bind("127.0.0.1:0").unwrap(), Arc::new(Mutex::new(String::new())));
        let (at, hears) = (origin.local_addr().unwrap(), heard.clone());
        std::thread::spawn(move || {
            for mut from in origin.incoming().flatten() {
                let mut some = [0; 4096];
                let n = from.read(&mut some).unwrap_or(0);
                hears.lock().unwrap().push_str(&String::from_utf8_lossy(&some[..n]));
                let _ = from.write_all(b"HTTP/1.1 200 OK\r\nx-appd: 1\r\ncontent-type: application/json\r\ncontent-length: 2\r\nconnection: close\r\n\r\n{}");
            }
        });
        let word = sign::uuid();
        let edge = Edge::new(None, Some(word.clone()));
        let port = edge.listen("127.0.0.1:0").unwrap();
        edge.enrol("phone", front::config(&json!({ "origin": format!("http://{at}"), "app": "shop" })).unwrap()).unwrap();
        for path in ["/_health", "/_edge/nodes/phone", "/_edge/nodes/phone/outbox", "/_mesh/phone", "/@phone/shop/main/bag", "/@phone/shop/main/_watch"] {
            for no in [&[][..], &["another"], &[&word, "another"], &[""]] {
                assert_eq!(ask(port, path, no), "403", "{path} {no:?}");
            }
            // What everybody did on this device is not for the app either: it asks for its own person's.
            assert_eq!(ask(port, path, &[&word]) == "403", path.ends_with("/outbox"), "{path}");
        }
        assert_eq!(ask(port, "/@phone/shop/main/bag", &[&word]), "200");
        let heard = heard.lock().unwrap().to_lowercase();
        assert!(heard.contains("get /shop/main/bag "), "{heard}");
        assert!(!heard.contains("x-appd-word") && !heard.contains(&word), "{heard}");
    }
}
