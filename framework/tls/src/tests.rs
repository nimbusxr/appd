//! The helper with somebody at each end: whoever asks, as workerd does, and a system that wants to be shown a certificate. The certificates are made for
//! each test, with `openssl`.
use super::*;
use std::path::PathBuf;
use rustls::ServerConfig;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
use rustls::server::WebPkiClientVerifier;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, UnixStream};
use tokio_rustls::TlsAcceptor;

/// A folder for one test, gone when that is over.
struct Folder(PathBuf);
impl Drop for Folder { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
impl Folder {
    fn new() -> Folder {
        static NTH: AtomicUsize = AtomicUsize::new(0);
        let at = std::env::temp_dir().join(format!("appd-tls-{}-{}", std::process::id(), NTH.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&at).unwrap();
        Folder(at)
    }
    fn openssl(&self, args: &str) {
        let it = Command::new("openssl").args(args.split(' ')).current_dir(&self.0).output().expect("openssl makes the certificates");
        assert!(it.status.success(), "openssl {args}: {}", String::from_utf8_lossy(&it.stderr));
    }
    fn read(&self, name: &str) -> String { std::fs::read_to_string(self.0.join(name)).unwrap() }
    fn write(&self, name: &str, text: &str) { std::fs::write(self.0.join(name), text).unwrap() }
    /// An authority: `<name>.crt`.
    fn authority(&self, name: &str) -> String {
        self.openssl(&format!("req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -keyout {name}.key -out {name}.crt -days 30 -subj /CN={name}"));
        self.read(&format!("{name}.crt"))
    }
    /// Somebody with a certificate from that: both in one text.
    fn from(&self, authority: &str, name: &str, kind: &str, days: u32) -> String {
        self.openssl(&format!("req -new -newkey {kind} -nodes -keyout {name}.key -out {name}.csr -subj /CN={name}"));
        self.write(&format!("{name}.ext"), "subjectAltName=DNS:localhost,IP:127.0.0.1\n");
        self.openssl(&format!("x509 -req -in {name}.csr -CA {authority}.crt -CAkey {authority}.key -set_serial {} -days {days} -extfile {name}.ext -out {name}.crt", 1 + name.len()));
        self.read(&format!("{name}.crt")) + &self.read(&format!("{name}.key"))
    }
}
const EC: &str = "ec -pkeyopt ec_paramgen_curve:P-256";

/// A system that takes whoever shows a certificate from `lets_in`, and says to each who they are and what they sent. Where it is.
async fn system(shows: &str, lets_in: Option<&str>, line: bool) -> u16 {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let builder = ServerConfig::builder_with_provider(provider.clone()).with_safe_default_protocol_versions().unwrap();
    let builder = match lets_in {
        Some(authority) => {
            let mut roots = rustls::RootCertStore::empty();
            roots.add(CertificateDer::from_pem_slice(authority.as_bytes()).unwrap()).unwrap();
            builder.with_client_cert_verifier(WebPkiClientVerifier::builder_with_provider(roots.into(), provider).build().unwrap())
        }
        None => builder.with_no_client_auth(),
    };
    let config = builder.with_single_cert(certificate::all(shows).unwrap(), PrivateKeyDer::from_pem_slice(shows.as_bytes()).unwrap()).unwrap();
    let (acceptor, listener) = (TlsAcceptor::from(Arc::new(config)), TcpListener::bind("127.0.0.1:0").await.unwrap());
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let acceptor = acceptor.clone();
            tokio::spawn(async move {
                let Ok(mut stream) = acceptor.accept(stream).await else { return };
                let who = stream.get_ref().1.peer_certificates().map_or("nobody".into(), |all| certificate::about(&all[0]).unwrap().name);
                if line {
                    // It speaks first, and then says again what it hears.
                    stream.write_all(format!("hello {who}\n").as_bytes()).await.unwrap();
                    let mut some = [0; 64];
                    while let Ok(n @ 1..) = stream.read(&mut some).await { if some[..n] == *b"end" { break } stream.write_all(&some[..n]).await.unwrap(); }
                    let _ = stream.shutdown().await;
                    return;
                }
                let answers = service_fn(move |request: Request<Incoming>| {
                    let (who, told, path) = (who.clone(), request.headers().contains_key(TELLS), request.uri().to_string());
                    let host = request.headers()["host"].to_str().unwrap().to_string();
                    async move {
                        let body = request.into_body().collect().await?.to_bytes();
                        Ok::<_, hyper::Error>(Response::builder().header(TELLS, "refused").header("x-who", who).body(Full::new(Bytes::from(format!("{path} {told} {} {}", host.split(':').next().unwrap(), String::from_utf8_lossy(&body))))).unwrap())
                    }
                });
                let _ = hyper::server::conn::http1::Builder::new().serve_connection(TokioIo::new(stream), answers).await;
            });
        }
    });
    port
}
/// The helper, and where it listens.
async fn helper(folder: &Folder, files: Vec<PathBuf>) -> PathBuf {
    let socket = folder.0.join("s/tls");
    let listener = listens(&socket).unwrap();
    tokio::spawn(Arc::new(Helper::new(Files::of(files).unwrap())).serves(UnixListener::from_std(listener).unwrap()));
    socket
}
/// Asks as workerd does. The status, what the helper says became of it, who the system says one is, and the body.
async fn asks(socket: &Path, method: &str, path: &str, tells: Option<serde_json::Value>, body: &str) -> (u16, String, String, String) {
    let (mut sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(UnixStream::connect(socket).await.unwrap())).await.unwrap();
    tokio::spawn(connection);
    let mut request = Request::builder().method(method).uri(path).header("host", "localhost:1");
    if let Some(tells) = tells { request = request.header(TELLS, tells.to_string()); }
    let answer = sender.send_request(request.body(Full::new(Bytes::from(body.to_string()))).unwrap()).await.unwrap();
    let said = |name: &str| answer.headers().get(name).map_or(String::new(), |it| it.to_str().unwrap().into());
    let (status, became, who) = (answer.status().as_u16(), said(TELLS), said("x-who"));
    (status, became, who, String::from_utf8(answer.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap())
}
fn tells(port: u16, certificate: Option<&str>, own: Option<&[&str]>) -> Option<serde_json::Value> {
    Some(json!({ "to": format!("https://localhost:{port}"), "certificate": certificate, "own": own }))
}

#[tokio::test(flavor = "multi_thread")]
async fn each_question_is_asked_with_the_certificate_that_came_with_it_and_nobody_outside_is_told_how() {
    let f = Folder::new();
    let (ca, us) = (f.authority("theirs"), f.authority("ours"));
    let port = system(&f.from("theirs", "localhost", EC, 30), Some(&us), false).await;
    let socket = helper(&f, vec![]).await;
    for (name, kind) in [("first", EC), ("second", "rsa:2048"), ("third", "ed25519")] {
        let shown = f.from("ours", name, kind, 30);
        for _ in 0..2 {
            // (What the system says in that header is not the helper's word.)
            assert_eq!(asks(&socket, "POST", "/loans?due=1", tells(port, Some(&shown), Some(&[&ca])), "a book").await, (200, String::new(), name.into(), "/loans?due=1 false localhost a book".into()));
        }
    }
    let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!((mode(&socket), mode(socket.parent().unwrap())), (0o600, 0o700));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_certificate_changes_while_everybody_asks_and_nobody_notices() {
    let f = Folder::new();
    let (ca, us) = (f.authority("theirs"), f.authority("ours"));
    let port = system(&f.from("theirs", "localhost", EC, 30), Some(&us), false).await;
    let socket = helper(&f, vec![]).await;
    let both = Arc::new([f.from("ours", "before", EC, 30), f.from("ours", "after", EC, 30)]);
    let (changed, over) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    let all: Vec<_> = (0..8).map(|_| {
        let (socket, both, changed, over, ca) = (socket.clone(), both.clone(), changed.clone(), over.clone(), ca.clone());
        tokio::spawn(async move {
            let mut seen = [0, 0];
            while !over.load(Ordering::SeqCst) {
                let now = usize::from(changed.load(Ordering::SeqCst));
                let (status, _, who, why) = asks(&socket, "POST", "/", tells(port, Some(&both[now]), Some(&[&ca])), "").await;
                assert_eq!((status, who.as_str()), (200, ["before", "after"][now]), "{why}");
                seen[now] += 1;
            }
            seen
        })
    }).collect();
    tokio::time::sleep(Duration::from_millis(400)).await;
    changed.store(true, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(400)).await;
    over.store(true, Ordering::SeqCst);
    for one in all { let [before, after] = one.await.unwrap(); assert!(before > 5 && after > 5, "{before}, {after}"); }
}

#[tokio::test(flavor = "multi_thread")]
async fn why_the_two_do_not_trust_each_other_is_said() {
    let f = Folder::new();
    let (ca, us, other) = (f.authority("theirs"), f.authority("ours"), f.authority("other"));
    let port = system(&f.from("theirs", "localhost", EC, 30), Some(&us), false).await;
    let socket = helper(&f, vec![]).await;
    let (good, strange) = (f.from("ours", "good", EC, 30), f.from("other", "strange", EC, 30));
    // (Whose certificate it was, whoever asks has to know: with another one of ours it may be taken.)
    let because = async |tells, of: &str| { let (status, became, _, why) = asks(&socket, "POST", "/", tells, "").await; assert_eq!((status, became.as_str()), (502, of), "{why}"); assert!(!why.contains("PRIVATE") && !why.contains(&good[40..60]), "{why}"); why };
    let said = async |tells| because(tells, "refused").await;
    let has = |why: String, part: &str| assert!(why.contains(part), "{why}");
    has(said(tells(port, Some(&good), Some(&[&other]))).await, "from none of your own authorities");
    has(said(tells(port, Some(&good), Some(&[]))).await, "from none of your own authorities");
    has(said(tells(port, Some(&good), None)).await, "from no authority that this system trusts");
    has(said(tells(port, None, Some(&[&ca]))).await, "it wants to be shown a certificate");
    has(because(tells(port, Some(&strange), Some(&[&ca])), "ours").await, "it does not take the certificate that it was shown");
    has(said(tells(port, Some(&good.replace("CERTIFICATE", "SOMETHING")), Some(&[&ca]))).await, "there is no certificate in it");
    let elsewhere = json!({ "to": format!("https://127.0.0.2.nip.localhost:{port}"), "certificate": good, "own": [ca] });
    has(said(Some(elsewhere)).await, "it was asked as 127.0.0.2.nip.localhost, and shows one for localhost, 127.0.0.1");
    has(said(Some(json!({ "to": format!("http://localhost:{port}") }))).await, "https://");
    // One that speaks without encrypting, and nobody at all.
    let plain = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = plain.local_addr().unwrap().port();
    tokio::spawn(async move { while let Ok((mut stream, _)) = plain.accept().await { let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\ncontent-length: 0\r\n\r\n").await; let _ = stream.read(&mut [0; 2000]).await; } });
    has(said(tells(at, Some(&good), Some(&[&ca]))).await, "does not encrypt");
    let nobody = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    assert_eq!(asks(&socket, "POST", "/", tells(nobody, Some(&good), Some(&[&ca])), "").await.1, "nobody");
}

#[tokio::test(flavor = "multi_thread")]
async fn whoever_made_its_certificate_by_itself_is_believed_where_that_one_was_added() {
    let f = Folder::new();
    f.openssl("req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -keyout self.key -out self.crt -days 30 -subj /CN=self -addext subjectAltName=DNS:localhost");
    let (itself, other) = (f.read("self.crt"), f.authority("other"));
    let port = system(&(itself.clone() + &f.read("self.key")), None, false).await;
    let socket = helper(&f, vec![]).await;
    assert_eq!(asks(&socket, "GET", "/", tells(port, None, Some(&[&itself])), "").await.0, 200);
    assert_eq!(asks(&socket, "GET", "/", tells(port, None, Some(&[&other])), "").await.1, "refused");
    let elsewhere = json!({ "to": format!("https://127.0.0.1:{port}"), "own": [itself] });
    assert!(asks(&socket, "GET", "/", Some(elsewhere), "").await.3.contains("for another name"));
}

#[tokio::test(flavor = "multi_thread")]
async fn files_with_authorities_are_read_again_and_one_that_is_not_in_order_changes_nothing() {
    let f = Folder::new();
    let (first, second) = (f.authority("first"), f.authority("second"));
    let ports = [system(&f.from("first", "localhost", EC, 30), None, false).await, system(&f.from("second", "localhost", EC, 30), None, false).await];
    std::fs::create_dir(f.0.join("own")).unwrap();
    f.write("own/a.pem", &first);
    let socket = helper(&f, vec![f.0.join("own")]).await;
    let believed = async || { let mut all = vec![]; for port in ports { all.push(asks(&socket, "GET", "/", tells(port, None, Some(&[])), "").await.0 == 200); } all };
    let there = async || serde_json::from_str::<serde_json::Value>(&asks(&socket, "GET", "/authorities", None, "").await.3).unwrap();
    let after = async || tokio::time::sleep(LOOKED).await;
    const LOOKED: Duration = Duration::from_millis(1100);
    assert_eq!(believed().await, [true, false]);
    f.write("own/b.pem", &second);
    after().await;
    assert_eq!(believed().await, [true, true]);
    f.write("own/a.pem", &first[..first.len() / 2]);
    after().await;
    assert_eq!(believed().await, [true, true]);
    let said = there().await;
    assert!(said["problem"].as_str().unwrap().contains("own/a.pem: "), "{said}");
    assert_eq!(said["authorities"].as_array().unwrap().iter().map(|one| one["name"].as_str().unwrap()).collect::<Vec<_>>(), ["first", "second"]);
    std::fs::remove_file(f.0.join("own/a.pem")).unwrap();
    after().await;
    assert_eq!((believed().await, there().await["problem"].is_null()), (vec![false, true], true));
    // And one that is not in order at the beginning is said at the beginning.
    f.write("own/c.pem", "nothing");
    std::fs::remove_file(f.0.join("own/b.pem")).unwrap();
    assert!(Files::of(vec![f.0.join("own")]).err().unwrap().contains("there is no certificate in "));
    assert!(Files::of(vec![f.0.join("nowhere")]).is_err());
    // A server does what else it is there for, and says it all the same. Where there is no such folder, there are none.
    assert!(Files::on_a_server(vec![f.0.join("own")], None).now().1.unwrap().contains("there is no certificate in "));
    // What it reads there may be a copy (framework/server/keeper.sh). An operator is told where the original is.
    let copy = Files::on_a_server(vec![f.0.join("first.crt")], Some("/authorities".into()));
    assert_eq!(copy.now().0.iter().map(|one| (one.about.name.as_str(), one.from.as_str())).collect::<Vec<_>>(), [("first", "/authorities")]);
    assert_eq!(Files::on_a_server(vec![f.0.join("own/c.pem")], Some("/authorities".into())).now().1.unwrap(), "there is no certificate in /authorities");
    let none = Files::on_a_server(vec![f.0.join("nowhere")], None);
    assert_eq!((none.now().0.len(), none.now().1), (0, None));
}

#[tokio::test(flavor = "multi_thread")]
async fn what_is_handed_over_is_looked_at_before_anybody_goes_by_it() {
    let f = Folder::new();
    let ca = f.authority("ours");
    let (good, other, over) = (f.from("ours", "good", "rsa:2048", 30), f.from("ours", "other", EC, 30), f.from("ours", "over", EC, 0));
    let (cert, key) = (f.read("good.crt"), f.read("good.key"));
    f.openssl("pkey -in good.key -aes256 -passout pass:made-up -out locked.key");
    let socket = helper(&f, vec![]).await;
    let looks = async |at: &str, text: &str| serde_json::from_str::<serde_json::Value>(&asks(&socket, "POST", at, None, text).await.3).unwrap();
    // In any order, with what stands between it and its authority, and with words around it.
    f.openssl("x509 -in good.crt -noout -fingerprint -sha256 -out print");
    let print = f.read("print").trim().split_once('=').unwrap().1.to_string();
    for text in [good.clone(), format!("{key}{cert}"), format!("of the library\n{ca}{key}{cert}")] {
        let said = looks("/certificate", &text).await;
        assert_eq!((said["ok"][0]["name"].as_str(), said["ok"][0]["fingerprint"].as_str()), (Some("good"), Some(print.as_str())), "{said}");
    }
    for (text, why) in [("nothing", "there is no certificate in it"), (&cert, "no key"), (&key, "there is no certificate in it"), (&format!("{cert}{}", f.read("other.key")), "the key in it is not the certificate's"), (&format!("{cert}{}", f.read("locked.key")), "locked with a password"), (&over, "the certificate of over: it ran out on 20"), (&good[..good.len() / 3], "not whole")] {
        let said = looks("/certificate", text).await;
        let no = said["no"].as_str().unwrap_or_else(|| panic!("{why}: {said}"));
        assert!(no.contains(why) && !no.contains("BEGIN PRIVATE") && !no.contains(&key[40..60]), "{no}");
    }
    assert_eq!(looks("/authority", &format!("{ca}{}", f.authority("second"))).await["ok"].as_array().unwrap().len(), 2);
    assert!(looks("/authority", &key).await["no"].as_str().unwrap().contains("there is no certificate in it"));
    let _ = other;
}

/// Opens a line, as the host does.
async fn opens(socket: &Path, tells: serde_json::Value, first: &str) -> (serde_json::Value, UnixStream) {
    let mut line = UnixStream::connect(socket).await.unwrap();
    line.write_all(b"CONNECT somewhere:1 HTTP/1.1\r\nhost: somewhere:1\r\n\r\n").await.unwrap();
    let until = async |line: &mut UnixStream, end: &str| { let mut all = vec![]; while !all.ends_with(end.as_bytes()) { all.push(line.read_u8().await.unwrap()); } String::from_utf8(all).unwrap() };
    assert!(until(&mut line, "\r\n\r\n").await.starts_with("HTTP/1.1 200"));
    line.write_all(format!("{tells}\n{first}").as_bytes()).await.unwrap();
    (serde_json::from_str(&until(&mut line, "\n").await).unwrap(), line)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_line_carries_what_both_say_and_why_it_ended_can_be_asked() {
    let f = Folder::new();
    let (ca, us, _) = (f.authority("theirs"), f.authority("ours"), f.authority("other"));
    let port = system(&f.from("theirs", "localhost", EC, 30), Some(&us), true).await;
    let socket = helper(&f, vec![]).await;
    let (good, strange) = (f.from("ours", "good", EC, 30), f.from("other", "strange", EC, 30));
    let to = |certificate: &str, own: &str, id: &str| json!({ "to": format!("localhost:{port}"), "certificate": certificate, "own": [own], "id": id });
    let (said, mut line) = opens(&socket, to(&good, &ca, "a"), "early").await;
    assert_eq!(said, json!({ "there": true }));
    let mut heard = [0; 16];
    line.read_exact(&mut heard).await.unwrap();
    assert_eq!(&heard, b"hello good\nearly");
    line.write_all(b"end").await.unwrap();
    assert_eq!(line.read(&mut heard).await.unwrap(), 0);
    let why = async |id: &str| serde_json::from_str::<serde_json::Value>(&asks(&socket, "GET", &format!("/ended/{id}"), None, "").await.3).unwrap()["why"].clone();
    assert!(why("a").await.is_null());
    // It says only afterwards that it does not take the certificate (TLS 1.3).
    let (_, mut line) = opens(&socket, to(&strange, &ca, "b"), "").await;
    assert_eq!(line.read(&mut heard).await.unwrap(), 0);
    assert!(why("b").await.as_str().unwrap().contains("it does not take the certificate that it was shown"));
    // And who does not trust it says so at once.
    let (said, _) = opens(&socket, to(&good, &us, "c"), "").await;
    assert!(said["there"] == true && said["no"].as_str().unwrap().contains("from none of your own authorities"), "{said}");
    let nobody = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let (said, _) = opens(&socket, json!({ "to": format!("localhost:{nobody}"), "own": [ca] }), "").await;
    assert!(said["there"] == false && said["no"].is_string(), "{said}");
}

#[test]
fn what_was_made_of_a_certificate_is_made_anew_after_an_hour_however_often_it_is_used() {
    let (helper, tells, begins) = (Helper::new(Files::of(vec![]).unwrap()), Tells { to: "https://bank.example".into(), certificate: None, own: Some(vec![]), id: String::new() }, Instant::now());
    let at = |minutes: u64| helper.knows_at(&tells, begins + Duration::from_secs(minutes * 60)).unwrap().config;
    let first = at(0);
    // Somebody asks with it every minute.
    for minute in 1..60 { assert!(Arc::ptr_eq(&first, &at(minute)), "it was made anew after {minute} minutes"); }
    let second = at(60);
    assert!(!Arc::ptr_eq(&first, &second));
    assert!(Arc::ptr_eq(&second, &at(61)));
}
