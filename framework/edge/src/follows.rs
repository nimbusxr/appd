//! An answer that goes on, for whoever asks at this machine: framework/host/src/follows.ts says how that goes, and this
//! does the same on threads.
//!
//! The rest is asked for as the first was: at the origin while that can be reached, and here otherwise. When that becomes
//! another, up to where somebody was told counts no more (framework/core/src/follows.rs), and the answer ends. Whoever
//! asked asks again, and is answered by whoever does so then.
use crate::http::{hears, with_room};
use crate::listen::{head, Said};
use crate::node::{Incoming, Node};
use crate::runtime::Response;
use appd_core::follows::FOLLOWS;
use serde_json::Value;
use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// For how long what a component needs may be out of reach before the answer ends.
const AWAY: Duration = Duration::from_secs(30);
/// An empty line is sent when nothing else was for so long, but in plain text: whether somebody is still there shows only
/// when something is sent to them.
const ALIVE: Duration = Duration::from_secs(15);
/// The longest that one answer goes on.
const LONGEST: Duration = Duration::from_secs(1800);

/// `first`: what was said when it was asked.
pub(crate) fn goes_on(node: Arc<Node>, asked: Incoming, first: Response) -> Said {
    match Open::begins(node, &asked) {
        // (That it cannot be written any more is that whoever asked has gone.)
        Ok(open) => Said::Taken(Box::new(move |mut out| drop(goes(&open.0, asked, first.shown(), &mut out)))),
        Err(no) => Said::Answer(no),
    }
}
/// One that is counted as open for as long as this is there (`Node::begins`).
struct Open(Arc<Node>, u32);
impl Open {
    fn begins(node: Arc<Node>, asked: &Incoming) -> Result<Open, Response> {
        let n = node.begins(asked)?;
        Ok(Open(node, n))
    }
}
impl Drop for Open {
    fn drop(&mut self) {
        self.0.ends(self.1);
    }
}

fn goes(node: &Arc<Node>, asked: Incoming, mut first: Response, out: &mut impl Write) -> std::io::Result<()> {
    let (began, plain) = (Instant::now(), first.content_type.starts_with("text/plain"));
    let mut from = told(&mut first);
    out.write_all(head(&first, None, true).as_bytes())?;
    out.write_all(&first.body)?;

    let mut place = asked.path.split('/').skip(1);
    let hears = hears(node, format!("/{}/{}/_watch", place.next().unwrap_or(""), place.next().unwrap_or("")));
    let (mut watch, mut n, mut changed, mut away, mut last) = (String::new(), 0, false, None::<Instant>, Instant::now());
    while let Some(up_to) = from.as_ref().filter(|_| began.elapsed() < LONGEST) {
        let mut line = if changed { hears.lines.try_recv().ok() } else { hears.lines.recv_timeout(ALIVE.saturating_sub(last.elapsed())).ok() };
        // All that was said meanwhile is one question.
        while let Some(said) = line {
            if let Some(id) = serde_json::from_str::<Value>(&said).unwrap_or(Value::Null)["watch"].as_str() {
                watch = id.to_string();
            }
            line = hears.lines.try_recv().ok();
        }
        let quiet = last.elapsed() >= ALIVE;
        n += 1;
        let ours = [("x-watch".to_string(), format!("{watch}/on;n={n}")), (FOLLOWS.to_string(), up_to.clone())];
        let headers = asked.headers.iter().filter(|(name, _)| !ours.iter().any(|(one, _)| name.eq_ignore_ascii_case(one))).cloned().chain(ours.clone()).collect();
        let again = Incoming { method: asked.method.clone(), path: asked.path.clone(), query: asked.query.clone(), headers, body: Vec::new() };
        let Some(mut more) = with_room(|| node.handle(&again)) else { return Ok(()) };
        changed = more.status == 503 && away.get_or_insert_with(Instant::now).elapsed() < AWAY;
        if changed {
            std::thread::sleep(Duration::from_millis(500));
            continue;
        }
        if !(200..300).contains(&more.status) {
            return Ok(());
        }
        away = None;
        from = told(&mut more);
        if !more.body.is_empty() {
            out.write_all(&more.body)?;
        } else if quiet && !plain {
            out.write_all(b"\n")?;
        }
        if quiet || !more.body.is_empty() {
            last = Instant::now();
        }
    }
    Ok(())
}

/// Up to where whoever asked was told with this. It is between the node and whoever answers it.
fn told(response: &mut Response) -> Option<String> {
    response.headers.extract_if(.., |(name, _)| name == FOLLOWS).last().map(|(_, up_to)| up_to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::front;
    use serde_json::json;
    use std::io::Read;
    use std::net::{TcpListener, TcpStream};
    use std::sync::Mutex;
    use tungstenite::Message;

    /// An origin where there is one thing to tell, and another once that was asked for the rest. Where it listens, and up to
    /// where whoever asked had been told, each time, with what they read by.
    fn origin() -> (String, Arc<Mutex<Vec<[String; 2]>>>) {
        let (listener, asked) = (TcpListener::bind("127.0.0.1:0").unwrap(), Arc::new(Mutex::new(Vec::new())));
        let (at, says) = (format!("http://{}", listener.local_addr().unwrap()), asked.clone());
        std::thread::spawn(move || {
            let answers = |mut from: TcpStream, head: String| {
                let header = |name: &str| head.lines().find_map(|line| line.strip_prefix(&format!("{name}: "))).unwrap_or("").to_string();
                let (told, by) = (header("x-appd-follows"), header("x-watch"));
                let (said, up_to) = match (told.as_str(), by.ends_with("n=1")) {
                    ("", _) => ("one\n", "x-appd-follows: :1\r\n"),
                    (":1", true) => ("", "x-appd-follows: :1\r\n"),
                    _ => ("two\n", ""),
                };
                says.lock().unwrap().push([told, by]);
                let _ = write!(from, "HTTP/1.1 200 OK\r\nx-appd: 1\r\n{up_to}content-type: application/x-ndjson\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{said}", said.len());
            };
            for mut from in listener.incoming().flatten() {
                let mut some = [0; 4096];
                let seen = from.peek(&mut some).unwrap_or(0);
                let head = String::from_utf8_lossy(&some[..seen]).into_owned();
                if !head.starts_with("GET /library/main/_watch ") {
                    let _ = from.read(&mut some);
                    answers(from, head);
                    continue;
                }
                let (mut watch, asked) = (tungstenite::accept(from).unwrap(), says.clone());
                std::thread::spawn(move || {
                    let _ = watch.send(Message::Text(json!({ "watch": "4.maya" }).to_string().into()));
                    while asked.lock().unwrap().len() < 2 {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    let _ = watch.send(Message::Text(json!({ "changed": ["on"] }).to_string().into()));
                    let _ = watch.read();
                });
            }
        });
        (at, asked)
    }

    #[test]
    fn whoever_has_as_many_open_as_one_may_is_refused_one_more_until_one_of_them_is_over() {
        let node = Node::open("phone", front::config(&json!({ "origin": "http://127.0.0.1:9", "app": "library" })).unwrap(), None).unwrap();
        let asks = |session: &str| {
            let headers = vec![("Authorization".to_string(), format!("Bearer {session}"))];
            Open::begins(node.clone(), &Incoming { method: "GET".into(), path: "/library/main/loans/live".into(), query: String::new(), headers, body: Vec::new() })
        };
        let mut open: Vec<Open> = (0..appd_engine::Follows::EACH).map(|_| asks("maya").ok().unwrap()).collect();
        let no = asks("maya").err().unwrap();
        assert_eq!((no.status, no.headers.iter().any(|(name, said)| name == "retry-after" && said == "15")), (429, true));
        assert!(asks("noah").is_ok());
        open.remove(41);
        open.push(asks("maya").ok().unwrap());
        assert!(asks("maya").is_err());
    }

    #[test]
    fn whoever_asks_here_is_told_what_the_origin_says_as_it_says_it() {
        let (at, asked) = origin();
        let node = Node::open("phone", front::config(&json!({ "origin": at, "app": "library" })).unwrap(), None).unwrap();
        let incoming = Incoming { method: "GET".into(), path: "/library/main/loans/live".into(), query: String::new(), headers: Vec::new(), body: Vec::new() };
        let (first, mut out) = (node.handle(&incoming), Vec::new());
        goes(&node, incoming, first, &mut out).unwrap();
        let said = String::from_utf8(out).unwrap();
        let (head, body) = said.split_once("\r\n\r\n").unwrap();
        assert_eq!(body, "one\ntwo\n");
        // It is over when the connection is, and up to where they were told is not theirs to know.
        assert!(head.contains("\r\nconnection: close") && !head.contains("content-length") && !head.contains(FOLLOWS), "{head}");
        assert_eq!(*asked.lock().unwrap(), [["", ""], [":1", "4.maya/on;n=1"], [":1", "4.maya/on;n=2"]].map(|two| two.map(str::to_string)));
    }
}
