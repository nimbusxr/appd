//! What a follower is asked, over HTTP. An object is named as its place in the bucket,
//! `do/<namespace>/<actor>`, and what is sent is, byte for byte, what workerd would put there.
//!
//!   GET  /v1/who                                         who this follower is
//!   PUT  /v1/do/<ns>/<actor>?id&session&from&to&stored   take this; the bucket has up to `stored`.
//!        With `alarm`, in milliseconds since 1970 (0: never), and `name`, the object's, in hex: when
//!        it is to be woken. With `begin`, a frame, and `size`: the first `size` bytes are what the session starts
//!        from, the object as of that frame. With `gone`, another frame: something was deleted before that, and
//!        a start from earlier is to be replaced. 204 got it, 202 the same, and begin again, the log is
//!        long; 409 somebody took the object over, 412 something before it is missing
//!   POST /v1/do/<ns>/<actor>?id&before&session           stop listening to leaders before epoch
//!        `before`, and say what S3 may not have of `session`: each part as from, to, length
//!        (32 bits each, big-endian) and its bytes
//!   POST /v1/home?id&term&home                           the cell moves to region `home`, from term
//!        `term` on. 409: it has moved meanwhile
//!   POST /v1/placed?region                               one follower to another: that region's
//!        bucket has this now. Lines: object, session, up to where, in how many files, from which start
//!   POST /v1/everywhere?file                             a file that workerd's file interface (it is called R2 there) put into one
//!        region's bucket, `services/r2/…`, is to be in both. 204 neither lacks what the other has, 503 one cannot be reached
//!   GET  /v1/status                                      how much it keeps, and where the cell is
//!
//! `id` is who is meant. 421: that was another, whose disk is gone. With two regions whoever leads
//! objects says `term` and `home` with everything: where the cell is, as far as it knows. 409: it is
//! not there any more.
//! Each request is signed with the followers' key: HMAC-SHA256 over the method, the path with its
//! query, and the SHA-256 of the body. It is not encrypted, as what workerd's processes say to each
//! other is not: both need a private network.
use std::collections::HashMap;
use std::convert::Infallible;
use std::io;
use std::sync::Arc;

use bytes::Bytes;
use hmac::{Hmac, KeyInit, Mac};
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use sha2::{Digest, Sha256};
use tokio::net::TcpListener;

use crate::relay::{Begin, Relay};
use crate::rules::{Alarm, Answer, Place};
use crate::upload::{Region, everywhere};

/// The most one part may be. workerd uploads what it captured since the last time at once, so a
/// large import is one part.
const LARGEST: usize = 1 << 30;

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn mac(key: &[u8], method: &str, target: &str, body: &[u8]) -> Hmac<Sha256> {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("a key of any length will do");
    mac.update(format!("relay v1\n{method}\n{target}\n{}", hex(&Sha256::digest(body))).as_bytes());
    mac
}

/// What a request says in `authorization`.
pub fn signature(key: &[u8], method: &str, target: &str, body: &[u8]) -> String {
    format!("Relay {}", hex(&mac(key, method, target, body).finalize().into_bytes()))
}

fn signed(key: &[u8], request: &Request<Incoming>, target: &str, body: &[u8]) -> bool {
    let said = request.headers().get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Relay "));
    let Some(said) = said.filter(|s| s.len() == 64 && s.is_ascii()) else { return false };
    let bytes: Option<Vec<u8>> = (0..32).map(|i| u8::from_str_radix(&said[2 * i..2 * i + 2], 16).ok()).collect();
    bytes.is_some_and(|b| mac(key, request.method().as_str(), target, body).verify_slice(&b).is_ok())
}

fn say(status: StatusCode, body: impl Into<Bytes>) -> Response<Full<Bytes>> {
    let mut response = Response::new(Full::new(body.into()));
    *response.status_mut() = status;
    response
}

/// What requests are answered with.
pub struct Follower {
    pub relay: Arc<Relay>,
    pub key: Vec<u8>,
    pub regions: Vec<Region>,
}

/// By how many seconds a bucket may be behind and nobody calls it late.
const LATE: u64 = 10;

impl Follower {
    fn region(&self, name: Option<&&str>) -> Option<usize> {
        self.regions.iter().position(|r| Some(&r.name.as_str()) == name)
    }

    fn status(&self) -> String {
        let (relay, now) = (&self.relay, crate::relay::now());
        let ((parts, bytes), (home, unsettled)) = (relay.holds(), relay.home());
        let quiet = now.saturating_sub(home.heard);
        let behind: Vec<_> = self.regions.iter().enumerate().map(|(r, region)| format!("\"{}\":{}", region.name, relay.due(r, LATE).len())).collect();
        format!(
            "{{\"who\":\"{}\",\"parts\":{parts},\"bytes\":{bytes},\"oldest\":{},\"term\":{},\"home\":\"{}\",\"quiet\":{quiet},\"there\":{},\"unsettled\":{unsettled},\"behind\":{{{}}}}}",
            relay.who,
            relay.oldest().map_or(0, |at| now.saturating_sub(at)),
            home.term,
            self.regions[home.region].name,
            home.heard.saturating_sub(home.since),
            behind.join(",")
        )
    }
}

async fn answer(me: &Follower, mut request: Request<Incoming>) -> Response<Full<Bytes>> {
    let Follower { relay, key, regions } = me;
    let target = request.uri().path_and_query().map_or_else(String::new, ToString::to_string);
    let Ok(body) = Limited::new(request.body_mut(), LARGEST).collect().await else {
        return say(StatusCode::BAD_REQUEST, "the body did not arrive");
    };
    let body = body.to_bytes();
    let path = request.uri().path().to_owned();
    if request.method() == Method::GET && path == "/v1/status" {
        return say(StatusCode::OK, me.status());
    }
    if !signed(key, &request, &target, &body) {
        return say(StatusCode::FORBIDDEN, "not signed with the followers' key");
    }
    let query: HashMap<&str, &str> = request.uri().query().unwrap_or("").split('&').filter_map(|p| p.split_once('=')).collect();
    let (term, home) = (query.get("term").and_then(|n| n.parse::<u64>().ok()), me.region(query.get("home")));
    if request.method() == Method::POST && path == "/v1/placed" {
        let Some(region) = me.region(query.get("region")) else { return say(StatusCode::BAD_REQUEST, "no such region") };
        for line in String::from_utf8_lossy(&body).lines() {
            let words: Vec<&str> = line.split(' ').collect();
            if let [object, session, through, files, began] = words[..]
                && let (Ok(session), Ok(through), Ok(files), Ok(began)) = (session.parse(), through.parse(), files.parse(), began.parse())
            {
                relay.placed((object, session), region, (began, through), files);
            }
        }
        return say(StatusCode::NO_CONTENT, "");
    }
    if request.method() == Method::POST && path == "/v1/everywhere" {
        let Some(file) = query.get("file").filter(|f| f.starts_with("services/r2/") && f.split('/').all(word)) else { return say(StatusCode::BAD_REQUEST, "no such file") };
        return match everywhere(regions, file).await {
            Ok(()) => say(StatusCode::NO_CONTENT, ""),
            Err(e) => say(StatusCode::SERVICE_UNAVAILABLE, e.to_string()),
        };
    }
    let meant = query.get("id") == Some(&relay.who.as_str());
    if request.method() == Method::POST && path == "/v1/home" {
        let (Some(term), Some(home)) = (term, home) else { return say(StatusCode::BAD_REQUEST, "term and home say where") };
        return match meant {
            false => say(StatusCode::MISDIRECTED_REQUEST, relay.who.clone()),
            true if relay.claim(term, home).await => say(StatusCode::NO_CONTENT, ""),
            true => say(StatusCode::CONFLICT, "it has moved meanwhile"),
        };
    }
    if regions.len() > 1 {
        let (Some(term), Some(home)) = (term, home) else { return say(StatusCode::BAD_REQUEST, "term and home say where the cell is") };
        if !relay.hear(term, home).await {
            return say(StatusCode::CONFLICT, "the cell is at home elsewhere");
        }
    }
    if request.method() == Method::GET && path == "/v1/who" {
        return say(StatusCode::OK, relay.who.clone());
    }
    let Some(object) = path.strip_prefix("/v1/").filter(|o| named(o)) else {
        return say(StatusCode::NOT_FOUND, "no such thing here");
    };
    if !meant {
        return say(StatusCode::MISDIRECTED_REQUEST, relay.who.clone());
    }
    let long = |name: &str| query.get(name).and_then(|n| n.parse::<u64>().ok());
    let short = |name: &str| query.get(name).and_then(|n| n.parse::<u32>().ok());
    if request.method() == Method::PUT {
        let (Some(session), Some(from), Some(to), Some(stored)) = (long("session"), short("from"), short("to"), short("stored")) else {
            return say(StatusCode::BAD_REQUEST, "session, from, to and stored are numbers");
        };
        let begin = short("begin").map(|frame| (frame, long("size").unwrap_or(0) as usize));
        let Some((whole, part)) = body.split_at_checked(begin.map_or(0, |(_, size)| size)) else {
            return say(StatusCode::BAD_REQUEST, "what it starts from is cut short");
        };
        if (from < to) == part.is_empty() {
            return say(StatusCode::BAD_REQUEST, "a part has bytes, and bytes are a part");
        }
        let begin = begin.map(|(frame, size)| Begin { frame, gone: short("gone").unwrap_or(0), whole: (size > 0).then_some(whole) });
        let name = query.get("name").filter(|n| n.len() % 2 == 0 && n.bytes().all(|b| b.is_ascii_hexdigit())).unwrap_or(&"");
        let alarm = long("alarm").map(|at| Some(Alarm { at, name: (*name).to_owned() }).filter(|a| a.at > 0));
        return match relay.take_with(Place { object, session, stored }, begin, (from, to), part, alarm).await {
            Answer::Got => say(StatusCode::NO_CONTENT, ""),
            Answer::Long => say(StatusCode::ACCEPTED, ""),
            Answer::Sealed => say(StatusCode::CONFLICT, "somebody took the object over"),
            Answer::Gap => say(StatusCode::PRECONDITION_FAILED, "something before this is missing"),
        };
    }
    if request.method() == Method::POST {
        let (Some(before), Some(session)) = (long("before"), long("session")) else {
            return say(StatusCode::BAD_REQUEST, "before and session are numbers");
        };
        return match relay.seal(object, before, session).await {
            Err(e) => say(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
            Ok(parts) => {
                let mut out = Vec::new();
                for p in parts {
                    for n in [p.from, p.to, p.body.len() as u32] {
                        out.extend(n.to_be_bytes());
                    }
                    out.extend(p.body);
                }
                say(StatusCode::OK, out)
            }
        };
    }
    say(StatusCode::METHOD_NOT_ALLOWED, "")
}

/// A part of a key in the bucket.
fn word(w: &str) -> bool {
    !w.is_empty() && w.len() <= 256 && w.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `do/<namespace>/<actor>`, each a word: it becomes a key in the bucket.
fn named(object: &str) -> bool {
    let mut words = object.split('/');
    words.next() == Some("do") && words.next().is_some_and(word) && words.next().is_some_and(word) && words.next().is_none()
}

/// Answer whoever connects, until the program ends.
pub async fn serve(listener: TcpListener, follower: Arc<Follower>) -> io::Result<()> {
    loop {
        let (stream, _) = listener.accept().await?;
        stream.set_nodelay(true)?;
        let follower = Arc::clone(&follower);
        tokio::spawn(async move {
            let service = service_fn(|request| async { Ok::<_, Infallible>(answer(&follower, request).await) });
            let _ = hyper::server::conn::http1::Builder::new().serve_connection(TokioIo::new(stream), service).await;
        });
    }
}
