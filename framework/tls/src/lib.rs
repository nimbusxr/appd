//! Makes the encrypted connections of a host (ADR 161), with what it is told for each of them: which certificate to show, and whom to believe.
//!
//! workerd is told both when it starts and never again, so a new certificate would mean starting everything again. This stands beside workerd and is told
//! with each question. Nothing is set here and nothing is kept but what is in use, so there is nothing that could be out of date.
//!
//! It listens at a socket that is a file, which nobody but its own user may open, and speaks HTTP there:
//!
//! - A request with the header `x-appd-tls` ([`Tells`], in JSON) is for a system outside. It goes there without that header, and the answer comes back.
//!   Where there is none the answer has the header `x-appd-tls`, which says what became of the question, and its body says why.
//! - `CONNECT` opens a line to a system that does not speak HTTP. The first thing said on it is a line of JSON ([`Tells`]), the answer is another ([`Opened`]),
//!   and from then on it is the other side's. `GET /ended/<id>` says why a line ended, if the other side said so.
//! - `POST /certificate` and `POST /authority` say whether what is sent is in order. `GET /authorities` says which there are in files on this machine.
//!
//! Only what needs it comes this way: whatever shows no certificate and trusts whom everybody trusts goes out of workerd itself.
pub mod certificate;
mod line;
mod own;
mod words;

use bytes::Bytes;
use certificate::{now_s, over, pair};
use http_body_util::{BodyExt, Full, Limited, combinators::BoxBody};
use hyper::body::Incoming;
use hyper::header::{HeaderMap, HeaderName, HeaderValue};
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode, Uri};
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::{Client, connect::HttpConnector};
use hyper_util::rt::{TokioExecutor, TokioIo, TokioTimer};
pub use own::Files;
use own::{Own, authorities};
use rustls::ClientConfig;
use rustls::client::danger::ServerCertVerifier;
use rustls::crypto::CryptoProvider;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, VecDeque};
use std::io;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};
use tokio::net::UnixListener;
use words::{Lost, lost};

const TELLS: &str = "x-appd-tls";
/// How long somebody has to take a connection. (Whoever asks waits no longer for an answer to a change, and leaves before that if it only looks.)
const CONNECTS: Duration = Duration::from_secs(8);
/// How long a connection is kept that nobody uses, and what is known of a certificate and its authorities.
const KEEPS: Duration = Duration::from_secs(60);
const KNOWS: Duration = Duration::from_secs(300);
/// How long what was made of them is good, however often it is used: an authority may run out meanwhile.
const GOOD: Duration = Duration::from_secs(3600);
/// How much one question may tell of certificates.
const TELLS_MOST: usize = 512 * 1024;
/// Why so many lines ended is remembered, for whoever asks right away.
const ENDED_MOST: usize = 200;

/// What a connection is made with.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Tells {
    /// Where to: `https://host:port`, and for a line `host:port`.
    to: String,
    /// The certificate to show and its key, in one text (PEM).
    #[serde(default)]
    certificate: Option<String>,
    /// To be believed is whoever has a certificate from one of these (PEM) or of those in files here, and nobody else. Left out: whom this system trusts.
    #[serde(default)]
    own: Option<Vec<String>>,
    /// What a line is called, for whoever asks why it ended.
    #[serde(default)]
    id: String,
}
/// What is said first on a line.
#[derive(Serialize)]
pub(crate) struct Opened {
    /// None: it is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    no: Option<String>,
    /// Somebody is there, and an encrypted connection does not come about.
    there: bool,
}

type Body = BoxBody<Bytes, hyper::Error>;
type Sends = Client<HttpsConnector<HttpConnector>, Incoming>;

/// What a certificate and a list of authorities come to, for as long as somebody asks with them.
#[derive(Clone)]
pub(crate) struct Known {
    config: Arc<ClientConfig>,
    sends: Sends,
    /// None: no certificate is shown. Otherwise why it does not count any more, if so.
    until: Option<certificate::About>,
    own: bool,
}
impl Known {
    fn lost(&self, e: &(dyn std::error::Error + 'static)) -> Lost {
        lost(e, self.own, self.until.as_ref().map(|about| over(about, now_s())))
    }
}

pub struct Helper {
    files: Files,
    provider: Arc<CryptoProvider>,
    system: OnceLock<Result<Arc<dyn ServerCertVerifier>, String>>,
    /// By what it was made of; when that was, and when it was used last.
    known: Mutex<HashMap<[u8; 32], (Known, Instant, Instant)>>,
    ended: Mutex<VecDeque<(String, String)>>,
}

/// What the log of this host has of it: the same once a minute, however often it is asked for.
pub(crate) fn says(what: &str) {
    static SAID: Mutex<Vec<(String, Instant)>> = Mutex::new(Vec::new());
    let mut said = held(&SAID);
    said.retain(|(_, at)| at.elapsed() < Duration::from_secs(60));
    if said.iter().any(|(it, _)| it == what) { return; }
    said.push((what.into(), Instant::now()));
    eprintln!("[tls] {what}");
}
pub(crate) fn held<T>(it: &Mutex<T>) -> MutexGuard<'_, T> { it.lock().unwrap_or_else(|e| e.into_inner()) }

/// A socket at `path` that nobody but this user can open: it is in a folder of its own.
fn listens(path: &Path) -> io::Result<std::os::unix::net::UnixListener> {
    if let Some(folder) = path.parent().filter(|folder| !folder.as_os_str().is_empty()) {
        std::fs::DirBuilder::new().recursive(true).mode(0o700).create(folder)?;
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))?;
    }
    // (That of one which ended without taking it away.)
    match std::fs::remove_file(path) { Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e), _ => {} }
    let listener = std::os::unix::net::UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

/// Listens at `socket`. What this gives runs until the program ends, on a thread of whoever calls it. `files`: those with the operator's own authorities, or
/// folders of them. An error: nobody can listen there.
pub fn starts(socket: &Path, files: Files) -> Result<impl FnOnce() + Send + use<>, String> {
    let helper = Arc::new(Helper::new(files));
    let listener = listens(socket).map_err(|e| format!("{}: {e}", socket.display()))?;
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).thread_name("tls").enable_all().build().map_err(|e| e.to_string())?;
    Ok(move || runtime.block_on(async {
        match UnixListener::from_std(listener) { Ok(listener) => helper.serves(listener).await, Err(e) => says(&format!("nobody listens: {e}")) }
    }))
}

impl Helper {
    pub fn new(files: Files) -> Helper {
        Helper { files, provider: Arc::new(rustls::crypto::aws_lc_rs::default_provider()), system: OnceLock::new(), known: Mutex::default(), ended: Mutex::default() }
    }

    pub async fn serves(self: Arc<Self>, listener: UnixListener) {
        loop {
            let stream = match listener.accept().await {
                Ok((stream, _)) => stream,
                // (There are too many open, say: some of them end.)
                Err(e) => { says(&format!("a connection was not taken: {e}")); tokio::time::sleep(Duration::from_millis(100)).await; continue }
            };
            let helper = self.clone();
            tokio::spawn(async move {
                let answers = service_fn(move |request| { let helper = helper.clone(); async move { Ok::<_, std::convert::Infallible>(helper.answers(request).await) } });
                // (Whoever asks may leave at any time.)
                let _ = hyper::server::conn::http1::Builder::new().max_buf_size(TELLS_MOST + 64 * 1024).timer(TokioTimer::new()).header_read_timeout(None).serve_connection(TokioIo::new(stream), answers).with_upgrades().await;
            });
        }
    }

    async fn answers(self: Arc<Self>, mut request: Request<Incoming>) -> Response<Body> {
        if request.method() == Method::CONNECT {
            tokio::spawn(async move { if let Ok(line) = hyper::upgrade::on(request).await { line::leads(&self, TokioIo::new(line)).await } });
            return Response::new(nothing());
        }
        if let Some(tells) = request.headers_mut().remove(TELLS) { return self.passes(request, &tells).await; }
        let (method, path) = (request.method().clone(), request.uri().path().to_string());
        let said = match (&method, path.as_str()) {
            (&Method::GET, "/authorities") => { let (all, problem) = self.files.now(); json!({ "authorities": *all, "problem": problem }) }
            (&Method::GET, path) if path.starts_with("/ended/") => json!({ "why": self.why_ended(&path[7..]).await }),
            (&Method::POST, "/certificate" | "/authority") => {
                let text = match Limited::new(request.into_body(), TELLS_MOST).collect().await { Ok(all) => String::from_utf8_lossy(&all.to_bytes()).into_owned(), Err(_) => return whole(StatusCode::PAYLOAD_TOO_LARGE, json!({ "no": format!("that is more than {} KB", TELLS_MOST / 1024) }).to_string()) };
                let now = now_s();
                let found = if path == "/certificate" { pair(&text).map(|(_, about)| vec![about]) } else { authorities(&text, "").map(|all| all.into_iter().map(|one| one.about).collect()) };
                match found.and_then(|all| match all.iter().find_map(|about| Some(format!("the certificate of {}: {}", about.name, over(about, now)?))) { Some(why) => Err(why), None => Ok(all) }) {
                    Ok(all) => json!({ "ok": all }),
                    Err(why) => json!({ "no": why }),
                }
            }
            _ => return whole(StatusCode::NOT_FOUND, json!({ "no": "there is nothing here" }).to_string()),
        };
        whole(StatusCode::OK, said.to_string())
    }

    /// A question for somebody outside, and what they answer.
    async fn passes(&self, mut request: Request<Incoming>, tells: &HeaderValue) -> Response<Body> {
        let Ok(tells) = serde_json::from_slice::<Tells>(tells.as_bytes()) else { return none("refused", "", "what it is to be asked with cannot be read".into()) };
        let to = &tells.to;
        let (known, uri) = match self.knows(&tells).and_then(|known| Ok((known, there(to, request.uri())?))) { Ok(it) => it, Err(why) => return none("refused", to, why) };
        *request.uri_mut() = uri;
        for name in between(request.headers()) { request.headers_mut().remove(name); }
        match known.sends.request(request).await {
            Ok(mut answer) => {
                for name in between(answer.headers()) { answer.headers_mut().remove(name); }
                answer.headers_mut().remove(TELLS);
                answer.map(|body| body.boxed())
            }
            Err(e) => match known.lost(&e) {
                Lost::Refused(why) => none("refused", to, why),
                Lost::Ours(why) => none("ours", to, why),
                Lost::Nobody(why) => none("nobody", to, why),
                // (Nor is one that never came about more than that.)
                Lost::Broken(why) => none(if e.is_connect() { "nobody" } else { "broken" }, to, why),
            },
        }
    }

    /// What it takes to connect with this. It is made once, and stays for as long as somebody asks with it: so there are connections that can be used again,
    /// and none of them is used by whoever comes with another certificate.
    pub(crate) fn knows(&self, tells: &Tells) -> Result<Known, String> { self.knows_at(tells, Instant::now()) }
    fn knows_at(&self, tells: &Tells, now: Instant) -> Result<Known, String> {
        let (mut print, mut own) = (Sha256::new(), None);
        // (How long each is stands before it, so that no two lists come to the same.)
        let mut adds = |part: &[u8]| { print.update((part.len() as u64).to_le_bytes()); print.update(part); };
        adds(tells.certificate.as_deref().unwrap_or("").as_bytes());
        if let Some(told) = &tells.own {
            let (files, _) = self.files.now();
            adds(b"own");
            for one in told { adds(one.as_bytes()); }
            for one in files.iter() { adds(one.cert.as_ref()); }
            own = Some((told, files));
        }
        let print: [u8; 32] = print.finalize().into();
        if let Some((known, made, used)) = held(&self.known).get_mut(&print) && now.duration_since(*made) < GOOD { *used = now; return Ok(known.clone()); }

        let verifier: Arc<dyn ServerCertVerifier> = match &own {
            Some((told, files)) => {
                let mut all = files.to_vec();
                for one in *told { all.extend(authorities(one, "").map_err(|why| format!("one of your own authorities is not in order: {why}"))?); }
                Arc::new(Own::new(&all, self.provider.clone()))
            }
            None => self.system.get_or_init(|| Ok(Arc::new(rustls_platform_verifier::Verifier::new(self.provider.clone()).map_err(|e| format!("whom this system trusts could not be read: {e}"))?))).clone()?,
        };
        let shows = tells.certificate.as_deref().map(|text| pair(text).map_err(|why| format!("the certificate that is to be shown is not in order: {why}"))).transpose()?;
        let builder = ClientConfig::builder_with_provider(self.provider.clone()).with_safe_default_protocol_versions().map_err(|e| e.to_string())?.dangerous().with_custom_certificate_verifier(verifier);
        let (config, until) = match shows {
            Some((key, about)) => (builder.with_client_cert_resolver(Arc::new(rustls::sign::SingleCertAndKey::from(key))), Some(about)),
            None => (builder.with_no_client_auth(), None),
        };
        let mut connects = HttpConnector::new();
        connects.enforce_http(false);
        connects.set_connect_timeout(Some(CONNECTS));
        connects.set_nodelay(true);
        let https = hyper_rustls::HttpsConnectorBuilder::new().with_tls_config(config.clone()).https_only().enable_http1().wrap_connector(connects);
        let sends = Client::builder(TokioExecutor::new()).pool_timer(TokioTimer::new()).pool_idle_timeout(KEEPS).set_host(false).build(https);
        let known = Known { config: Arc::new(config), sends, until, own: own.is_some() };
        let mut all = held(&self.known);
        // (What is under way with one goes on until it is over.)
        all.retain(|_, (_, _, used)| now.duration_since(*used) < KNOWS);
        all.insert(print, (known.clone(), now, now));
        Ok(known)
    }

    pub(crate) fn ends(&self, id: String, why: String) {
        let mut all = held(&self.ended);
        if all.len() >= ENDED_MOST { all.pop_front(); }
        all.push_back((id, why));
    }
    /// (The line may have ended for whoever asks a moment before this has heard why.)
    async fn why_ended(&self, id: &str) -> Option<String> {
        for _ in 0..5 {
            if let Some((_, why)) = held(&self.ended).iter().find(|(one, _)| one == id) { return Some(why.clone()); }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        None
    }
}

/// Where a question goes: to whom it was told, and for what it was asked.
fn there(to: &str, asked: &Uri) -> Result<Uri, String> {
    let to: Uri = to.parse().ok().filter(|to: &Uri| to.scheme_str() == Some("https") && to.host().is_some()).ok_or("it has no address that begins with https://")?;
    let mut parts = to.into_parts();
    parts.path_and_query = Some(asked.path_and_query().cloned().unwrap_or_else(|| hyper::http::uri::PathAndQuery::from_static("/")));
    Uri::from_parts(parts).map_err(|e| e.to_string())
}
/// The headers that are about the connection they come over, and not about what is said there.
fn between(headers: &HeaderMap) -> Vec<HeaderName> {
    let named = headers.get_all("connection").iter().filter_map(|it| it.to_str().ok()).flat_map(|it| it.split(',')).filter_map(|name| name.trim().parse().ok());
    ["connection", "keep-alive", "proxy-connection", "te", "trailer", "transfer-encoding", "upgrade"].into_iter().map(HeaderName::from_static).chain(named).filter(|name| headers.contains_key(name)).collect()
}
fn nothing() -> Body { Full::new(Bytes::new()).map_err(|no| match no {}).boxed() }
fn whole(status: StatusCode, said: String) -> Response<Body> {
    let mut answer = Response::new(Full::new(Bytes::from(said)).map_err(|no| match no {}).boxed());
    *answer.status_mut() = status;
    answer
}
/// There is no answer. `what`: "refused", "ours", "nobody" or "broken" ([`Lost`]).
fn none(what: &'static str, to: &str, why: String) -> Response<Body> {
    says(&format!("{to}: {why}"));
    let mut answer = whole(StatusCode::BAD_GATEWAY, why);
    answer.headers_mut().insert(TELLS, HeaderValue::from_static(what));
    answer
}

#[cfg(test)]
mod tests;
