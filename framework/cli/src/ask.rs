//! Asking a host for something. What is asked of its management API (`/_admin/...`) is asked at an address of its own, and signed
//! with this command's key (RFC 9421, framework/core/src/manage.rs judges it).
use crate::json::{map, say, Json};
use crate::places::{kept, keep};
use appd_core::method::looks;
use appd_core::sign::{self, Key};
use base64::Engine as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Once, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Why something was not done.
#[derive(Clone, Debug, Default)]
pub struct Wrong {
    pub message: String,
    pub code: String,
    pub detail: Json,
    /// Nobody answered: it may be asked again.
    pub unheard: bool,
}
pub type Done<T> = Result<T, Wrong>;
impl From<String> for Wrong { fn from(message: String) -> Wrong { Wrong { message, ..Wrong::default() } } }
impl From<&str> for Wrong { fn from(message: &str) -> Wrong { message.to_string().into() } }

/// Where a host listens that is started with `--port`.
static HERE: OnceLock<String> = OnceLock::new();
/// From now on everything is asked of the host at this port, where APPD_URL says, or on this machine.
pub fn at_port(port: f64) -> Done<()> {
    if port.fract() != 0.0 || !(2.0..=65535.0).contains(&port) { return Err("--port <n>: from 2 to 65535, and the host is managed one port below".into()); }
    let at = Address::of(&url())?;
    let _ = HERE.set(format!("{}://{}:{port}", at.scheme, at.host));
    Ok(())
}
pub fn url() -> String {
    HERE.get().cloned().or_else(|| set("APPD_URL")).unwrap_or_else(|| "http://127.0.0.1:8787".into())
}
/// What a variable says, unless that is nothing.
pub fn set(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|said| !said.is_empty())
}
/// Where the management API of the host is: APPD_ADMIN_URL, or one port below it, where `appd serve` has it.
pub fn management() -> Done<String> {
    if let Some(at) = set("APPD_ADMIN_URL") { return Ok(at.trim_end_matches('/').into()); }
    let at = Address::of(&url())?;
    let port = at.port.filter(|port| *port > 1).ok_or_else(|| format!("set APPD_ADMIN_URL: where the management API of {} is", url()))?;
    Ok(format!("{}://{}:{}", at.scheme, at.host, port - 1))
}
/// An address, taken apart.
pub struct Address { pub scheme: String, pub host: String, pub port: Option<u16> }
impl Address {
    pub fn of(url: &str) -> Done<Address> {
        let uri: ureq::http::Uri = url.parse().map_err(|_| format!("{url} is no address"))?;
        let scheme = uri.scheme_str().filter(|s| ["http", "https"].contains(s)).ok_or_else(|| format!("{url} is no address: it begins with http:// or https://"))?.to_lowercase();
        let usual = if scheme == "https" { 443 } else { 80 };
        Ok(Address { host: uri.host().unwrap_or_default().to_lowercase(), port: uri.port_u16().filter(|port| *port != usual), scheme })
    }
    /// The host, and the port where it is not the usual one.
    pub fn authority(&self) -> String {
        self.port.map_or(self.host.clone(), |port| format!("{}:{port}", self.host))
    }
    pub fn listens(&self) -> (String, u16) {
        (self.host.trim_matches(['[', ']']).into(), self.port.unwrap_or(if self.scheme == "https" { 443 } else { 80 }))
    }
}

/// What a host answered.
pub struct Said {
    pub status: u16,
    /// When to ask again, in seconds, where it says so.
    pub again: Option<u64>,
    /// It is only for a moment that this is not answered: something is being taken over, or has too much to do.
    pub away: bool,
    pub body: Json,
}
impl Said {
    /// What it says, unless that is a refusal.
    pub fn ok(self) -> Done<Json> {
        if self.status < 300 { return Ok(self.body); }
        let e = self.body.at("error");
        Err(Wrong { message: e.at("message").text().map_or(format!("HTTP {}", self.status), String::from), code: e.at("code").str().into(), detail: e.at("detail").clone(), unheard: false })
    }
}

fn agent() -> Done<&'static ureq::Agent> {
    static AGENT: OnceLock<Result<ureq::Agent, String>> = OnceLock::new();
    AGENT.get_or_init(|| {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let tls = ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::Rustls).root_certs(ureq::tls::RootCerts::PlatformVerifier).unversioned_rustls_crypto_provider(provider).build();
        Ok(ureq::Agent::config_builder().tls_config(tls).timeout_connect(Some(Duration::from_secs(10))).http_status_as_error(false).max_redirects(0).allow_non_standard_methods(true).build().into())
    }).as_ref().map_err(|e| Wrong::from(e.clone()))
}
/// One request, as it is.
pub fn send(method: &str, url: &str, headers: &[(&str, String)], body: Option<String>) -> Done<Said> {
    let mut request = ureq::http::Request::builder().method(method).uri(url);
    if body.is_some() { request = request.header("content-type", "application/json"); }
    for (name, value) in headers { request = request.header(*name, value); }
    let request = request.body(body.unwrap_or_default().into_bytes()).map_err(|e| format!("{url} cannot be asked: {e}"))?;
    let unheard = |e: ureq::Error| Wrong { message: match &e {
        ureq::Error::ConnectionFailed => format!("nobody answers at {}", at(url)),
        ureq::Error::Io(e) if e.kind() == std::io::ErrorKind::ConnectionRefused => format!("nobody answers at {}: is appd running there?", at(url)),
        _ => format!("{} did not answer: {e}", at(url)),
    }, unheard: true, ..Wrong::default() };
    let mut answer = agent()?.run(request).map_err(unheard)?;
    let again = answer.headers().get("retry-after").and_then(|it| it.to_str().ok()).map(|it| it.parse().unwrap_or(1));
    let away = answer.headers().contains_key("x-appd-away");
    let bytes = answer.body_mut().with_config().limit(1 << 30).read_to_vec().map_err(unheard)?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(Said { status: answer.status().as_u16(), again, away, body: Json::read(&text).unwrap_or_else(|_| Json::Text(text.into())) })
}
fn at(url: &str) -> String { Address::of(url).map_or(url.into(), |a| format!("{}://{}", a.scheme, a.authority())) }

/// A path as it goes into a request: what an address cannot hold is written in another way.
fn written(path: &str) -> String {
    escaped(path, |b| b.is_ascii_graphic() && !b"\"<>`{}#".contains(&b), false)
}
/// A text as one part of an address, or of what is behind its question mark.
pub fn part(text: &str) -> String {
    escaped(text, |b| b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b), false)
}
pub fn query<const N: usize>(all: [(&str, Option<String>); N]) -> String {
    let said: Vec<String> = all.into_iter().filter_map(|(name, it)| Some(format!("{name}={}", escaped(&it?, |b| b.is_ascii_alphanumeric() || b"*-._".contains(&b), true)))).collect();
    if said.is_empty() { String::new() } else { format!("?{}", said.join("&")) }
}
fn escaped(text: &str, stays: impl Fn(u8) -> bool, plus: bool) -> String {
    text.bytes().map(|b| if stays(b) { (b as char).to_string() } else if plus && b == b' ' { "+".into() } else { format!("%{b:02X}") }).collect()
}

/// Asks the management API, or an application.
pub fn api(method: &str, path: &str, body: Option<&Json>) -> Done<Said> {
    let managing = path == "/_admin" || path.starts_with("/_admin/");
    let (host, path) = (if managing { management()? } else { url() }, written(path));
    let body = body.map(Json::to_string);
    let headers = if managing { signed(&*mine()?, method, &host, &path, body.as_deref())? } else { vec![] };
    send(method, &format!("{host}{path}"), &headers, body)
}
/// Asks, and asks again where the host says to (a process is handing over what it has) or nobody answered: for what may be asked twice.
pub fn patiently(ask: impl Fn() -> Done<Said>) -> Done<Said> {
    let mut left = 30;
    over(ask, std::thread::sleep, |it| {
        let seconds = match it { Err(e) => e.unheard.then_some(1), Ok(said) => said.again.filter(|_| said.status == 503) };
        left -= 1;
        seconds.filter(|_| left >= 0)
    })
}
/// The same for somebody who waits for what they asked: only where the host says that this is for a moment, and they are told, once, that it is asked
/// again. A minute after they asked, nobody asks for them any more, and they have what the host said last. Where nobody answers they hear that at
/// once: perhaps nothing runs there.
fn waiting(ask: impl Fn() -> Done<Said>) -> Done<Said> {
    let began = Instant::now();
    a_minute(ask, || began.elapsed(), std::thread::sleep)
}
/// `passed`: since they asked.
fn a_minute(ask: impl Fn() -> Done<Said>, passed: impl Fn() -> Duration, nap: impl Fn(Duration)) -> Done<Said> {
    static TOLD: Once = Once::new();
    over(ask, nap, |it| {
        let said = it.as_ref().ok().filter(|said| said.status == 503 && said.away)?;
        let seconds = said.again.filter(|seconds| passed() + Duration::from_secs(*seconds) < Duration::from_secs(60))?;
        let why = said.body.at("error").at("message").text().map_or("this cannot be answered right now", |it| it.split(": ask again").next().unwrap_or(it));
        TOLD.call_once(|| crate::voice::say(&format!("{why}: waiting")));
        Some(seconds)
    })
}
/// Asks, and again after so many seconds as `wait` says to an answer, until it says none.
fn over(ask: impl Fn() -> Done<Said>, nap: impl Fn(Duration), mut wait: impl FnMut(&Done<Said>) -> Option<u64>) -> Done<Said> {
    loop {
        let it = ask();
        match wait(&it) { Some(seconds) => nap(Duration::from_secs(seconds)), None => return it }
    }
}
/// Asks the management API, and waits where it says to, if this only looks: a change could be made twice.
pub fn asked(method: &str, path: &str, body: Option<&Json>) -> Done<Said> {
    let ask = || api(method, path, body);
    if looks(method) { waiting(ask) } else { ask() }
}

// ---- keys. A key file is { "key": "<public half, base64>", "secret": "<private half, PKCS#8, base64>" }.

/// What stands before the 32 bytes of an Ed25519 key in PKCS#8.
const PKCS8: [u8; 16] = [0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20];

pub fn random<const N: usize>() -> Done<[u8; N]> {
    let mut all = [0; N];
    getrandom::fill(&mut all).map_err(|e| format!("this system gives no random numbers: {e}"))?;
    Ok(all)
}
/// A new key pair, as a key file holds it.
pub fn new_key() -> Done<(Key, Json)> {
    let seed = random::<32>()?;
    let key = Key::from_seed(seed);
    let file = map([("key", say(key.public())), ("secret", say(sign::b64(&[&PKCS8[..], &seed].concat())))]);
    Ok((key, file))
}
pub fn read_key(file: &Path) -> Done<Key> {
    let said = Json::read(&std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?).map_err(|e| format!("{}: {e}", file.display()))?;
    let secret = sign::unb64(said.at("secret").str()).filter(|it| it.len() == 48 && it.starts_with(&PKCS8));
    let seed = secret.and_then(|it| <[u8; 32]>::try_from(&it[16..]).ok()).ok_or_else(|| format!("there is no key in {}: appd keygen makes one", file.display()))?;
    Ok(Key::from_seed(seed))
}
/// The public half of a key file: of one that has no more than that, too.
pub fn public_in(file: &Path) -> Done<String> {
    let said = Json::read(&std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?).map_err(|e| format!("{}: {e}", file.display()))?;
    said.at("key").text().map(String::from).ok_or_else(|| format!("there is no key in {}", file.display()).into())
}
/// Writes a key where only its owner reads it.
pub fn write_key(file: &Path, key: &Json) -> Done<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(file).and_then(|mut to| to.write_all(format!("{}\n", key.pretty()).as_bytes())).map_err(|e| format!("{}: {e}", file.display()).into())
}
/// Whom a host started here lets manage it: whoever has the key that is made the first time, and whoever else it is told of.
pub fn operators_here() -> Done<String> {
    let file = kept("operator.json");
    if !file.exists() {
        keep(file.parent().unwrap_or(Path::new(".")))?;
        write_key(&file, &new_key()?.1)?;
    }
    Ok([format!("operator={}", read_key(&file)?.public()), set("APPD_OPERATORS").unwrap_or_default()].into_iter().filter(|it| !it.is_empty()).collect::<Vec<_>>().join(","))
}
/// The key this command manages a host with: in the file APPD_KEY names, or the one a host was started with here.
pub fn mine() -> Done<Arc<Key>> {
    static MINE: OnceLock<Arc<Key>> = OnceLock::new();
    if let Some(key) = MINE.get() { return Ok(key.clone()); }
    let file = set("APPD_KEY").map_or_else(|| kept("operator.json"), |it| std::path::absolute(it).unwrap_or_default());
    if !file.exists() { return Err(format!("a host is managed with a key, and there is none at {}: go to the folder where the host was started, or name the file of an operator's or a team's key in APPD_KEY", file.display()).into()); }
    let key = Arc::new(read_key(&file)?);
    Ok(MINE.get_or_init(|| key).clone())
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}
fn nonce() -> Done<String> {
    Ok(random::<16>()?.iter().map(|b| format!("{b:02x}")).collect())
}
/// The headers of a request of the management API, signed as RFC 9421 has it, with Ed25519.
fn signed(key: &Key, method: &str, host: &str, path: &str, body: Option<&str>) -> Done<Vec<(&'static str, String)>> {
    let (bare, search) = path.split_once('?').map_or((path, None), |(p, q)| (p, Some(format!("?{q}"))));
    let digest = body.map(|body| format!("sha-256=:{}:", sign::b64(&sign::sha256(body.as_bytes()))));
    let covers: Vec<(&str, String)> = [("@method", Some(method.to_string())), ("@authority", Some(Address::of(host)?.authority())), ("@path", Some(bare.into())), ("@query", search), ("content-digest", digest.clone())]
        .into_iter().filter_map(|(name, it)| Some((name, it?))).collect();
    let says = format!("({});created={};nonce=\"{}\";keyid=\"{}\";tag=\"appd-manage\"", covers.iter().map(|(name, _)| format!("\"{name}\"")).collect::<Vec<_>>().join(" "), now_ms() / 1000, nonce()?, key.public());
    let base = format!("{}\n\"@signature-params\": {says}", covers.iter().map(|(name, it)| format!("\"{name}\": {it}")).collect::<Vec<_>>().join("\n"));
    let mut all = vec![("signature-input", format!("appd={says}")), ("signature", format!("appd=:{}:", key.sign(&base)))];
    all.extend(digest.map(|it| ("content-digest", it)));
    Ok(all)
}
/// A token for what cannot sign: good for an hour at most, for all this key may do, or for less.
pub fn token(key: &Key, minutes: f64, look: bool, app: Option<&str>) -> Done<String> {
    let part = |it: Json| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(it.to_string());
    let iat = now_ms() / 1000;
    let what = format!("{}.{}", part(map([("alg", say("EdDSA")), ("typ", say("appd-manage+jwt")), ("kid", say(key.public()))])),
        part(map([("iat", say(iat)), ("exp", say(iat + (minutes * 60.0).round().max(0.0) as u64)), ("jti", say(nonce()?)), ("look", look.then_some(true.into())), ("app", app.map(Into::into))])));
    let signature = sign::unb64(&key.sign(&what)).unwrap_or_default();
    Ok(format!("{what}.{}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(signature)))
}
/// The operator's word on which teams, and which origin, an application trusts. The version must be higher than the last one's.
pub fn trust(key: &Key, app: &str, version: u64, origin: &Json, teams: Json) -> Json {
    let payload = map([("app", say(app)), ("version", say(version)), ("origin", Some(origin.clone())), ("teams", Some(teams))]).to_string();
    let signature = key.sign(&sign::trust_message(&payload));
    map([("payload", say(payload)), ("signer", say(key.public())), ("signature", say(signature))])
}

/// Gives a host the values of an operator's secrets, from a file of them: { "<name>": "<value>" }.
pub fn provide(file: &str) -> Done<()> {
    let said = Json::read(&std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?).map_err(|e| format!("{file}: {e}"))?;
    if !matches!(said, Json::Map(_)) { return Err(format!("{file}: secrets are written {{ \"<name>\": \"<value>\" }}").into()); }
    for (name, value) in said.entries() {
        let r = patiently(|| api("PUT", &format!("/_admin/secrets/{name}"), Some(&map([("value", Some(value.clone()))]))))?;
        r.ok().map_err(|e| Wrong::from(format!("the secret {name}: {}", e.message)))?;
    }
    Ok(())
}
/// Tells a host that whoever started it has published what it starts with: it is ready.
pub fn opened() -> Done<()> {
    patiently(|| api("POST", "/_admin/ready", None))?.ok().map(|_| ()).map_err(|e| format!("the host cannot be managed: {}", e.message).into())
}

/// The management API of one application.
pub struct Application(pub String);
/// How a change is to be made: though what is stored, or what a component has still to do, speaks against it (`force`), which components may stop by it, and
/// only if the application is still what it was with this fingerprint (`was`).
#[derive(Clone, Default)]
pub struct Though { pub force: bool, pub stop: Option<String>, pub was: Option<String> }
impl Though {
    pub fn said(&self) -> String { query([("force", self.force.then(|| "true".into())), ("stop", self.stop.clone().filter(|it| !it.is_empty())), ("was", self.was.clone())]) }
}
impl Application {
    pub fn ask(&self, method: &str, path: &str, body: Option<&Json>) -> Done<Json> {
        asked(method, &format!("/_admin/apps/{}{path}", self.0), body)?.ok()
    }
    pub fn status(&self) -> Done<Json> { self.ask("GET", "", None) }
    /// (A composition says how all of it is to be. Said twice, it is the same.)
    pub fn reconcile(&self, desired: &Json, though: &Though) -> Done<Json> {
        waiting(|| api("PUT", &format!("/_admin/apps/{}/composition{}", self.0, though.said()), Some(desired)))?.ok()
    }
}

/// The path of a key file somebody named, or of anything else.
pub fn path(said: &str) -> PathBuf { std::path::absolute(said).unwrap_or_else(|_| said.into()) }

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// Asks a host that takes `holds` seconds to say that it is away and when to ask again, until so many have passed; a clock goes on by itself.
    /// How many times it was asked, how long that took, and what came of it.
    fn asks(holds: u64, again: u64, until: u64) -> (usize, u64, Done<Json>) {
        let (times, now) = (Cell::new(0), Cell::new(0));
        let ask = || {
            times.set(times.get() + 1);
            now.set(now.get() + holds);
            let away = now.get() < until;
            let body = Json::read(if away { r#"{"error":{"code":"MOVING","message":"this cannot be reached: ask again in a moment"}}"# } else { "{}" }).unwrap();
            Ok(Said { status: if away { 503 } else { 200 }, again: away.then_some(again), away, body })
        };
        let came = a_minute(ask, || Duration::from_secs(now.get()), |it| now.set(now.get() + it.as_secs())).and_then(Said::ok);
        (times.get(), now.get(), came)
    }
    #[test]
    fn who_waits_is_told_what_the_host_said_once_a_minute_has_passed() {
        // A host that holds each question for 20 seconds first, a load balancer that has nobody, and one that has too much to do.
        for (holds, again, times, took) in [(20, 1, 3, 62), (0, 1, 60, 59), (0, 5, 12, 55)] {
            let (asked, passed, came) = asks(holds, again, u64::MAX);
            assert_eq!((asked, passed), (times, took), "{holds}, {again}");
            assert_eq!(came.unwrap_err().message, "this cannot be reached: ask again in a moment");
            // Whoever is there again before that is heard.
            let (_, passed, came) = asks(holds, again, 45);
            assert!(came.is_ok() && (45..=62).contains(&passed), "{holds}, {again}: {passed}");
        }
    }
}
