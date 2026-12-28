//! What a device listens with: HTTP/1.1 on threads, as much of it as a page, an app or another node speaks to
//! one. Whoever reaches the port can send it anything. So everything here has an end: how long the head of
//! a request is, how much it carries (framework/core/src/carries.rs), how long anybody is waited for, and how many
//! are heard at once. And nothing is set aside because somebody says how much will come.
use crate::runtime::Response;
use appd_core::carries::{carries, Carries, PASSES};
use appd_core::data::is_host;
use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

/// The first line of a request with its headers, and how many of those.
const HEAD: usize = 64 * 1024;
const HEADERS: usize = 128;
/// How long anybody is waited for.
#[derive(Clone, Copy)]
struct Waits {
    /// To begin, for whoever has said nothing yet, and to go on in the middle of a request.
    goes_on: Duration,
    /// All of a request.
    whole: Duration,
    /// Somebody who was answered may ask again on the same connection. Clients let go of one before this,
    /// so that none is closed just as it is used.
    idle: Duration,
}
const WAITS: Waits = Waits { goes_on: Duration::from_secs(30), whole: Duration::from_secs(600), idle: Duration::from_secs(360) };
/// How many are heard at once at one port. Whoever comes to this device's own is not kept out by what other
/// machines do at the one for them.
const AT_ONCE: usize = 512;

/// A request, all of it.
pub struct Asked {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}
/// What is said to it, or who has the connection from here on.
pub enum Said {
    Answer(Response),
    Taken(Box<dyn FnOnce(TcpStream) + Send>),
}

/// Listen until the program ends. Returns the port.
pub fn listen(address: &str, answer: impl Fn(Asked) -> Said + Send + Sync + 'static) -> Result<u16, String> {
    let cannot = |e: std::io::Error| format!("cannot listen on {address}: {e}");
    hear(TcpListener::bind(address).map_err(cannot)?, WAITS, answer).map_err(cannot)
}
fn hear(mut listener: TcpListener, waits: Waits, answer: impl Fn(Asked) -> Said + Send + Sync + 'static) -> std::io::Result<u16> {
    let at = listener.local_addr()?;
    let (answer, here, mut failed) = (Arc::new(answer), Arc::new(AtomicUsize::new(0)), 0);
    std::thread::spawn(move || loop {
        let Ok((stream, _)) = listener.accept() else {
            // Too many files are open, say: that passes. Or the system took the port back while the app slept,
            // as a phone may: then it is asked for again.
            std::thread::sleep(Duration::from_millis(50));
            failed += 1;
            if failed > 10 {
                if let Ok(again) = TcpListener::bind(at) {
                    listener = again;
                }
            }
            continue;
        };
        failed = 0;
        let one = One(here.clone());
        if here.fetch_add(1, Ordering::SeqCst) < AT_ONCE {
            let answer = answer.clone();
            let _ = std::thread::Builder::new().stack_size(256 * 1024).spawn(move || {
                let _one = one;
                Wire { stream, had: Vec::new(), waits }.converse(&*answer);
            });
        }
    });
    Ok(at.port())
}
/// One that is heard, until it is over however it ends.
struct One(Arc<AtomicUsize>);
impl Drop for One {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Why there is no request: whoever was there has gone, or is told what is wrong and heard no further.
enum No {
    Gone,
    Refused(Response),
}
impl From<std::io::Error> for No {
    fn from(_: std::io::Error) -> No {
        No::Gone
    }
}
fn refused(status: u16, code: &str, why: &str) -> No {
    No::Refused(Response::error(status, code, why))
}

struct Wire {
    stream: TcpStream,
    /// What was read and not used yet.
    had: Vec<u8>,
    waits: Waits,
}

impl Wire {
    fn converse(mut self, answer: &dyn Fn(Asked) -> Said) {
        let _ = self.stream.set_nodelay(true);
        let _ = self.stream.set_write_timeout(Some(self.waits.goes_on));
        let mut begins = self.waits.goes_on;
        loop {
            let (asked, last) = match self.request(begins) {
                Ok(it) => it,
                Err(No::Gone) => return,
                Err(No::Refused(why)) => {
                    let _ = self.say(&why, false, true);
                    return self.leave();
                }
            };
            begins = self.waits.idle;
            let only_head = asked.method == "HEAD";
            match answer(asked) {
                Said::Taken(by) => return by(self.stream),
                Said::Answer(response) => {
                    if self.say(&response, only_head, last).is_err() || last {
                        return self.leave();
                    }
                }
            }
        }
    }

    /// Read what there is, before `until`. Once that is over nothing is read, whoever goes on.
    fn more(&mut self, until: Instant) -> Result<(), No> {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(No::Gone);
        }
        self.stream.set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
        let mut some = [0u8; 16 * 1024];
        loop {
            match self.stream.read(&mut some) {
                Ok(0) => return Err(No::Gone),
                Ok(n) => {
                    self.had.extend_from_slice(&some[..n]);
                    return Ok(());
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return Err(e.into()),
            }
        }
    }

    /// The next request, if it begins that soon, and whether it is the last on this connection.
    fn request(&mut self, begins: Duration) -> Result<(Asked, bool), No> {
        let mut until = Instant::now() + begins;
        let mut seen = 0;
        let end = loop {
            if let Some(at) = self.had[seen..].windows(4).position(|four| four == b"\r\n\r\n") {
                break seen + at + 4;
            }
            if self.had.len() > HEAD {
                return Err(refused(431, "TOO_LARGE", "the head of a request has at most 64 KB"));
            }
            seen = self.had.len().saturating_sub(3);
            let first = self.had.is_empty();
            self.more(until)?;
            if first {
                until = Instant::now() + self.waits.goes_on;
            }
        };
        let head: Vec<u8> = self.had.drain(..end).collect();
        let mut room = [httparse::EMPTY_HEADER; HEADERS];
        let mut read = httparse::Request::new(&mut room);
        if !matches!(read.parse(&head), Ok(httparse::Status::Complete(all)) if all == head.len()) {
            return Err(refused(400, "BAD_REQUEST", "this is no request that can be read"));
        }
        let headers: Vec<(String, String)> = read.headers.iter().map(|h| (h.name.to_string(), String::from_utf8_lossy(h.value).into_owned())).collect();
        let (method, url, newer) = (read.method.unwrap_or("").to_string(), read.path.unwrap_or("").to_string(), read.version == Some(1));

        let all = |name: &str| headers.iter().filter(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, value)| value.trim()).collect::<Vec<_>>();
        let says = |name: &str, what: &str| all(name).iter().any(|value| value.split(',').any(|one| one.trim().eq_ignore_ascii_case(what)));
        // Whom it is for: one host, and a path there. (Before HTTP/1.1 nobody had to say the first.)
        if !url.starts_with('/') || !matches!(&all("host")[..], [one] if is_host(one)) && (newer || !all("host").is_empty()) {
            return Err(refused(400, "BAD_REQUEST", "it cannot be told what this is for: Host is one name or one address, with at most a port, and the line has a path"));
        }
        // How much there is of it. What two programs may read in two ways is read by nobody.
        let length = match (&all("transfer-encoding")[..], &all("content-length")[..]) {
            ([], []) => Some(0),
            ([], [one, others @ ..]) if others.iter().all(|other| other == one) && !one.is_empty() && one.bytes().all(|b| b.is_ascii_digit()) => Some(one.parse().unwrap_or(u64::MAX)),
            ([how], []) if newer && how.eq_ignore_ascii_case("chunked") => None,
            _ => return Err(refused(400, "BAD_REQUEST", "it cannot be told where this request ends")),
        };
        let may = carries(url.split('?').next().unwrap_or(""));
        if length.is_some_and(|length| length > (may.most + may.passes) as u64) {
            return Err(too_large(&may));
        }
        if length != Some(0) && says("expect", "100-continue") {
            if length.is_some_and(|length| length > may.most as u64) {
                return Err(too_large(&may));
            }
            self.stream.write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?;
        }
        let last = !newer || says("connection", "close");
        let mut body = Body { kept: Vec::new(), size: 0, may, until: Instant::now() + self.waits.whole };
        match length {
            Some(length) => self.take(length, &mut body)?,
            None => self.pieces(&mut body)?,
        }
        if body.size > body.may.most {
            return Err(too_large(&body.may));
        }
        Ok((Asked { method, url, headers, body: body.kept }, last))
    }

    /// So many bytes of a body. What is more than it may carry is let go by.
    fn take(&mut self, mut many: u64, body: &mut Body) -> Result<(), No> {
        while many > 0 {
            if self.had.is_empty() {
                self.more(body.until.min(Instant::now() + self.waits.goes_on))?;
            }
            let now = many.min(self.had.len() as u64) as usize;
            body.size += now;
            if body.size <= body.may.most {
                body.kept.extend_from_slice(&self.had[..now]);
            } else {
                body.kept = Vec::new();
                if body.size > body.may.most + body.may.passes {
                    return Err(too_large(&body.may));
                }
            }
            self.had.drain(..now);
            many -= now as u64;
        }
        Ok(())
    }
    /// A body that does not say how much there is of it: pieces that do.
    fn pieces(&mut self, body: &mut Body) -> Result<(), No> {
        let odd = || refused(400, "BAD_REQUEST", "it cannot be told where this request ends");
        loop {
            let line = self.line(body)?;
            let size = line.split(';').next().unwrap_or("").trim();
            if size.is_empty() || size.len() > 15 || !size.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(odd());
            }
            match u64::from_str_radix(size, 16).map_err(|_| odd())? {
                0 => break,
                size => self.take(size, body)?,
            }
            if !self.line(body)?.is_empty() {
                return Err(odd());
            }
        }
        // (What may be said after it is for nobody here.)
        for _ in 0..HEADERS {
            if self.line(body)?.is_empty() {
                return Ok(());
            }
        }
        Err(odd())
    }
    fn line(&mut self, body: &Body) -> Result<String, No> {
        loop {
            if let Some(end) = self.had.windows(2).position(|two| two == b"\r\n") {
                let line = String::from_utf8_lossy(&self.had[..end]).into_owned();
                self.had.drain(..end + 2);
                return Ok(line);
            }
            if self.had.len() > 4 * 1024 {
                return Err(refused(400, "BAD_REQUEST", "it cannot be told where this request ends"));
            }
            self.more(body.until.min(Instant::now() + self.waits.goes_on))?;
        }
    }

    fn say(&mut self, response: &Response, only_head: bool, last: bool) -> std::io::Result<()> {
        let none = matches!(response.status, 204 | 304);
        let mut all = head(response, (!none).then_some(response.body.len()), last).into_bytes();
        if !none && !only_head {
            all.extend_from_slice(&response.body);
        }
        self.stream.write_all(&all)
    }

    /// The end of it. Closed with something unread, a connection is broken instead, and what was said last may
    /// not arrive: so what still comes is let go by, for a moment, and not for ever.
    fn leave(mut self) {
        let (until, mut passed) = (Instant::now() + Duration::from_secs(2), 0);
        let _ = self.stream.shutdown(Shutdown::Write);
        while Instant::now() < until && passed < PASSES {
            self.had.clear();
            if self.more(until).is_err() {
                return;
            }
            passed += self.had.len();
        }
    }
}

/// What stands before the body of an answer. `length`: of the body. An answer that goes on does not say, and is the `last` on its
/// connection: it is over when that is.
pub(crate) fn head(response: &Response, length: Option<usize>, last: bool) -> String {
    let Response { status, content_type, headers, .. } = response;
    let why = ureq::http::StatusCode::from_u16(*status).ok().and_then(|status| status.canonical_reason()).unwrap_or("");
    let mut head = format!("HTTP/1.1 {status} {why}\r\ndate: {}\r\n", httpdate::fmt_http_date(SystemTime::now()));
    // How long it is, and what becomes of the connection, is said here. And nothing goes out as a header
    // that would be read as the end of one.
    let ours = ["content-type", "content-length", "transfer-encoding", "connection", "date"];
    let plain = |name: &str, value: &str| !name.is_empty() && name.bytes().all(|b| b.is_ascii_graphic() && b != b':') && value.bytes().all(|b| b == b'\t' || (b' '..=b'~').contains(&b));
    for (name, value) in headers.iter().filter(|(name, _)| !ours.iter().any(|one| name.eq_ignore_ascii_case(one))).chain([&("content-type".to_string(), content_type.clone())]) {
        if plain(name, value) {
            head += &format!("{name}: {value}\r\n");
        }
    }
    if let Some(length) = length {
        head += &format!("content-length: {length}\r\n");
    }
    if last {
        head += "connection: close\r\n";
    }
    head + "\r\n"
}

struct Body {
    kept: Vec<u8>,
    size: usize,
    may: Carries,
    until: Instant,
}
fn too_large(may: &Carries) -> No {
    No::Refused(Response { status: may.refusal.status, content_type: may.refusal.content_type.clone(), body: may.refusal.body.clone().into_bytes(), headers: Vec::new() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use appd_core::carries::CARRIES;
    use std::io::{BufRead, BufReader};

    /// Listens, and says back what was asked: "<method> <url> <bytes of the body>".
    fn there() -> u16 {
        listen("127.0.0.1:0", |asked| {
            let said = format!("{} {} {}", asked.method, asked.url, asked.body.len());
            Said::Answer(Response { status: 200, content_type: "text/plain".into(), body: said.into_bytes(), headers: vec![("x-one".into(), "1".into()), ("x-two".into(), "2\r\nset-cookie: a=b".into())] })
        })
        .unwrap()
    }
    fn to(port: u16) -> TcpStream {
        let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
        stream
    }
    /// One answer: its status, its headers, and what it says.
    fn answer(stream: &TcpStream) -> (u16, Vec<String>, String) {
        let mut from = BufReader::new(stream);
        let mut line = || {
            let mut line = String::new();
            from.read_line(&mut line).unwrap();
            line.trim_end().to_string()
        };
        let status = line().split(' ').nth(1).unwrap().parse().unwrap();
        let headers: Vec<String> = std::iter::from_fn(|| Some(line()).filter(|line| !line.is_empty())).collect();
        let length = headers.iter().find_map(|h| h.strip_prefix("content-length: ")).map_or(0, |n| n.parse().unwrap());
        let mut body = vec![0; length];
        from.read_exact(&mut body).unwrap();
        (status, headers, String::from_utf8(body).unwrap())
    }
    fn said(port: u16, request: &str) -> (u16, String) {
        let mut stream = to(port);
        stream.write_all(request.as_bytes()).unwrap();
        let (status, _, body) = answer(&stream);
        (status, body)
    }

    #[test]
    fn one_connection_is_good_for_one_request_after_the_other() {
        let mut stream = to(there());
        for (request, expected) in [
            ("GET /a?b=1 HTTP/1.1\r\nHost: x\r\n\r\n", "GET /a?b=1 0"),
            ("POST /b HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\n\r\nhello", "POST /b 5"),
            ("POST /c HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\n\r\n5;x=y\r\nhello\r\nA\r\n0123456789\r\n0\r\nx: y\r\n\r\n", "POST /c 15"),
            ("PURGE /d HTTP/1.1\r\nHost: x\r\n\r\n", "PURGE /d 0"),
        ] {
            stream.write_all(request.as_bytes()).unwrap();
            assert_eq!(answer(&stream).2, expected);
        }
        // Two at once are answered one after the other. And of a header, nothing goes out that would end it.
        stream.write_all(b"GET /e HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
        let (_, headers, _) = answer(&stream);
        assert!(headers.contains(&"x-one: 1".to_string()) && !headers.iter().any(|h| h.contains("cookie") || h.starts_with("x-two")), "{headers:?}");
        stream.write_all(b"HEAD /f HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").unwrap();
        let mut rest = String::new();
        stream.read_to_string(&mut rest).unwrap();
        assert!(rest.contains("content-length: 9\r\n") && rest.contains("connection: close\r\n") && rest.ends_with("\r\n\r\n"), "{rest}");
    }

    #[test]
    fn who_says_how_much_will_come_is_not_believed() {
        let port = there();
        for length in ["9999999999999999", "18446744073709551615", "99999999999999999999999999"] {
            let (status, body) = said(port, &format!("POST /x HTTP/1.1\r\nHost: x\r\nContent-Length: {length}\r\n\r\n0123456789"));
            assert!(status == 413 && body.contains("at most 4 MB"), "{status} {body}");
        }
        // Said, and not kept: it has gone, and nobody misses anything.
        drop({
            let mut stream = to(port);
            stream.write_all(b"POST /x HTTP/1.1\r\nHost: x\r\nContent-Length: 4000000\r\n\r\n0123456789").unwrap();
            stream
        });
        assert_eq!(said(port, "GET / HTTP/1.1\r\nHost: x\r\n\r\n").0, 200);
    }

    #[test]
    fn what_has_no_end_is_cut_off() {
        let port = there();
        // A head.
        let mut stream = to(port);
        let _ = stream.write_all(format!("GET / HTTP/1.1\r\nHost: x\r\nx: {}", "y".repeat(HEAD + 1)).as_bytes());
        assert_eq!(answer(&stream).0, 431);
        // A body, in pieces, for as long as anybody takes them.
        let (mut stream, piece) = (to(port), format!("10000\r\n{}\r\n", "y".repeat(0x10000)));
        stream.write_all(b"POST / HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\n\r\n").unwrap();
        let mut sent = 0;
        while sent < 200 << 20 && stream.write_all(piece.as_bytes()).is_ok() {
            sent += piece.len();
        }
        assert!(sent < 100 << 20, "{sent}");
        // One that is only a little too large is heard to its end, and told.
        let large = "y".repeat(CARRIES + 1);
        assert_eq!(said(port, &format!("POST / HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{large}", large.len())).0, 413);
        assert_eq!(said(port, &format!("POST / HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{}", large.len() - 1, &large[1..])).0, 200);
        // Nodes say more at once.
        assert_eq!(said(port, &format!("POST /_mesh/default HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{large}", large.len())).0, 200);
    }

    #[test]
    fn nobody_is_waited_for_for_ever() {
        let short = Waits { goes_on: Duration::from_millis(150), whole: Duration::from_millis(600), idle: Duration::from_millis(1500) };
        let port = hear(TcpListener::bind("127.0.0.1:0").unwrap(), short, |_| Said::Answer(Response::json(200, &serde_json::json!({})))).unwrap();
        // How long it is until the connection is closed, for somebody who says this and no more.
        let left = |says: &str, answered: bool| {
            let mut stream = to(port);
            stream.write_all(says.as_bytes()).unwrap();
            if answered {
                answer(&stream);
            }
            let from = Instant::now();
            let _ = stream.read(&mut [0; 16]);
            from.elapsed().as_millis()
        };
        for says in ["", "GET / HT", "POST / HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\n\r\nhe"] {
            assert!((100..1000).contains(&left(says, false)), "{says:?}");
        }
        // Whoever was answered may take longer to ask again.
        assert!((1300..4000).contains(&left("GET / HTTP/1.1\r\nHost: x\r\n\r\n", true)));
        // Somebody who always goes on, a little at a time, has an end as well.
        let (mut stream, from) = (to(port), Instant::now());
        stream.write_all(b"POST / HTTP/1.1\r\nHost: x\r\nContent-Length: 1000\r\n\r\n").unwrap();
        while stream.write_all(b"x").is_ok() && from.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(from.elapsed() < Duration::from_secs(4), "{:?}", from.elapsed());
        // And nothing is read once the time is over, however much there is.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut sends = to(listener.local_addr().unwrap().port());
        sends.write_all(b"x").unwrap();
        let mut wire = Wire { stream: listener.accept().unwrap().0, had: Vec::new(), waits: short };
        assert!(wire.more(Instant::now()).is_err() && wire.had.is_empty());
        assert!(wire.more(Instant::now() + Duration::from_secs(5)).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn a_port_that_the_system_took_back_is_asked_for_again() {
        use std::os::fd::AsRawFd;
        extern "C" {
            fn dup2(from: i32, to: i32) -> i32;
        }
        let (listener, other) = (TcpListener::bind("127.0.0.1:0").unwrap(), std::fs::File::open("/dev/null").unwrap());
        let its = listener.as_raw_fd();
        let port = hear(listener, WAITS, |_| Said::Answer(Response::json(200, &serde_json::json!({})))).unwrap();
        let asks = || {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).ok()?;
            stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
            stream.write_all(b"GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").ok()?;
            let mut said = String::new();
            stream.read_to_string(&mut said).ok()?;
            said.starts_with("HTTP/1.1 200").then_some(())
        };
        assert!(asks().is_some());
        // What it listened with is something else from here on. (Some systems let it hear one more.)
        assert!(unsafe { dup2(other.as_raw_fd(), its) } >= 0);
        let (until, mut heard) = (Instant::now() + Duration::from_secs(10), 0);
        while heard < 3 {
            assert!(Instant::now() < until, "nobody listens there any more");
            match asks() {
                Some(()) => heard += 1,
                None => std::thread::sleep(Duration::from_millis(20)),
            }
        }
    }

    #[test]
    fn what_could_be_read_in_two_ways_is_not_read() {
        let port = there();
        for odd in [
            "Content-Length: 5\r\nTransfer-Encoding: chunked", "Content-Length: 5\r\nContent-Length: 6", "Content-Length: +5", "Content-Length: 5, 5", "Content-Length: ",
            "Transfer-Encoding: gzip, chunked", "Transfer-Encoding: chunked\r\nTransfer-Encoding: chunked", "Transfer-Encoding : chunked", "x\u{0}y: 1",
        ] {
            assert_eq!(said(port, &format!("POST / HTTP/1.1\r\nHost: x\r\n{odd}\r\n\r\n0\r\n\r\n")).0, 400, "{odd}");
        }
        for piece in ["-1\r\n", "zz\r\n", "\r\n", "5\r\nhelloo\r\n"] {
            assert_eq!(said(port, &format!("POST / HTTP/1.1\r\nHost: x\r\nTransfer-Encoding: chunked\r\n\r\n{piece}")).0, 400, "{piece:?}");
        }
        assert_eq!(said(port, "nonsense\r\n\r\n").0, 400);
    }

    #[test]
    fn a_request_is_for_one_host_and_for_the_path_on_its_line() {
        let port = there();
        for (line, hosts) in [("/a", "Host: x\r\n"), ("/a", "host: [::1]:8790\r\n"), ("//a", "Host: library.example:80\r\n")] {
            assert_eq!(said(port, &format!("GET {line} HTTP/1.1\r\n{hosts}\r\n")), (200, format!("GET {line} 0")), "{line} {hosts}");
        }
        assert_eq!(said(port, "GET /a HTTP/1.0\r\n\r\n").0, 200);
        for (line, hosts) in [("/a", ""), ("/a", "Host:\r\n"), ("/a", "Host: x/b?\r\n"), ("/a", "Host: x\r\nHost: x\r\n"), ("/a", "Host: x, y\r\n"), ("http://x/a", "Host: x\r\n"), ("a", "Host: x\r\n"), ("*", "Host: x\r\n")] {
            assert_eq!(said(port, &format!("GET {line} HTTP/1.1\r\n{hosts}\r\n")).0, 400, "{line} {hosts}");
        }
        assert_eq!(said(port, "GET /a HTTP/1.0\r\nHost: x/b?\r\n\r\n").0, 400);
    }
}
