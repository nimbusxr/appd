//! How a node reaches the origin: over HTTPS, and by its certificate knows it is the origin.
//!
//! What goes over this is people's sessions, and copies of what is theirs. Plain HTTP carries
//! that only to this same machine, which it never leaves, or where whoever starts the node says
//! in so many words that it may (`plain`: for development). Anything else is refused before a
//! byte is sent.
//!
//! Whose certificates are believed is this system's to say, as for any program on it. Where the
//! origin's is not from an authority the system knows (a company's own), the node is given that
//! authority, and believes no other.
use crate::node::{Answered, Lost};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use crate::waits::Within;
use std::time::Duration;
use tungstenite::client::IntoClientRequest;
use tungstenite::WebSocket;

const CONNECTS: Duration = Duration::from_secs(2);
/// How long a connection is kept that nobody uses. workerd closes one after 15 seconds: whoever kept it as long would now and then send
/// something on one that is being closed, and take the origin for gone.
const KEEPS: Duration = Duration::from_secs(10);

pub use crate::front::may;

pub struct Wire {
    agent: ureq::Agent,
    tls: Arc<ClientConfig>,
}

impl Wire {
    /// `authority`: the file of the only authority whose certificates are believed (PEM).
    pub fn new(authority: Option<&str>) -> Result<Wire, String> {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let builder = ClientConfig::builder_with_provider(provider.clone()).with_safe_default_protocol_versions().map_err(|e| e.to_string())?;
        let (config, roots) = match authority {
            Some(file) => {
                let certs: Vec<CertificateDer<'static>> = CertificateDer::pem_file_iter(file).and_then(|all| all.collect()).map_err(|e| format!("{file} is not a certificate this can read: {e}"))?;
                if certs.is_empty() {
                    return Err(format!("{file} has no certificate in it"));
                }
                let mut store = RootCertStore::empty();
                for cert in &certs {
                    store.add(cert.clone()).map_err(|e| format!("{file}: {e}"))?;
                }
                let specific: Vec<ureq::tls::Certificate<'static>> = certs.iter().map(|cert| ureq::tls::Certificate::from_der(cert.as_ref()).to_owned()).collect();
                (builder.with_root_certificates(store).with_no_client_auth(), ureq::tls::RootCerts::from(specific))
            }
            None => {
                use rustls_platform_verifier::BuilderVerifierExt;
                (builder.with_platform_verifier().map_err(|e| e.to_string())?.with_no_client_auth(), ureq::tls::RootCerts::PlatformVerifier)
            }
        };
        let tls = ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::Rustls).root_certs(roots).unversioned_rustls_crypto_provider(provider).build();
        let agent = ureq::Agent::config_builder().tls_config(tls).timeout_connect(Some(CONNECTS)).max_idle_age(KEEPS).http_status_as_error(false).max_redirects(0).allow_non_standard_methods(true).build().into();
        Ok(Wire { agent, tls: Arc::new(config) })
    }

    /// One request, and all of its answer. `Err` where there is none, and whether it may have been heard.
    pub(crate) fn request(&self, method: &str, url: &str, headers: &[(String, String)], body: &[u8], within: Within) -> Result<Answered, Lost> {
        // Until it is on its way, what goes wrong is this node's to know.
        let here = |why: String| Lost::new(why, false);
        // (Another transport says how much came, and that it goes on: here each read has the time for silence anew.)
        let why = |e: ureq::Error| match e {
            ureq::Error::Timeout(ureq::Timeout::PerRead) => format!("nothing came for {} s", within.silent.as_secs()),
            ureq::Error::Timeout(ureq::Timeout::Global) => format!("not all of an answer came in {} s", within.whole.as_secs()),
            other => other.to_string(),
        };
        let mut request = ureq::http::Request::builder().method(method).uri(url);
        for (name, value) in headers {
            request = request.header(name.as_str(), value.as_str());
        }
        let request = request.body(body.to_vec()).map_err(|e| here(e.to_string()))?;
        let mut response = self.agent.run(self.agent.configure_request(request).timeout_global(Some(within.whole)).timeout_per_read(Some(within.silent)).timeout_connect(Some(within.connects.unwrap_or(CONNECTS))).build()).map_err(|e| { let sent = !nobody(&e); Lost::new(why(e), sent) })?;
        let headers = response.headers().iter().map(|(n, v)| (n.as_str().to_string(), v.to_str().unwrap_or("").to_string())).collect();
        let body = response.body_mut().with_config().limit(256 * 1024 * 1024).read_to_vec().map_err(|e| Lost::new(why(e), true))?;
        Ok(Answered { status: response.status().as_u16(), headers, body })
    }

    /// Open a watch at the origin. What is read from it gives up after `wait`, to be read again.
    pub fn watch(&self, origin: &str, path: &str, wait: Duration) -> Result<WebSocket<Stream>, String> {
        let uri: ureq::http::Uri = origin.parse().map_err(|_| "no address".to_string())?;
        let (host, secure) = (uri.host().unwrap_or_default().to_string(), uri.scheme_str() == Some("https"));
        let bare = host.trim_start_matches('[').trim_end_matches(']').to_string();
        let port = uri.port_u16().unwrap_or(if secure { 443 } else { 80 });
        // Each of its addresses in turn: a name often has several, and not all of them answer.
        let mut tried = Err("no such host".to_string());
        for address in (bare.as_str(), port).to_socket_addrs().map_err(|e| e.to_string())? {
            tried = TcpStream::connect_timeout(&address, CONNECTS).map_err(|e| e.to_string());
            if tried.is_ok() {
                break;
            }
        }
        let tcp = tried?;
        // (Longer while it is being opened: half an answer is none.)
        tcp.set_read_timeout(Some(Duration::from_secs(10))).map_err(|e| e.to_string())?;
        let control = tcp.try_clone().map_err(|e| e.to_string())?;
        let stream = if secure {
            let name = ServerName::try_from(bare).map_err(|e| e.to_string())?;
            Stream::Tls(Box::new(StreamOwned::new(ClientConnection::new(self.tls.clone(), name).map_err(|e| e.to_string())?, tcp)))
        } else {
            Stream::Plain(tcp)
        };
        let request = format!("{}{path}", origin.replacen("http", "ws", 1)).into_client_request().map_err(|e| e.to_string())?;
        let (socket, _) = tungstenite::client(request, stream).map_err(|e| e.to_string())?;
        control.set_read_timeout(Some(wait)).map_err(|e| e.to_string())?;
        Ok(socket)
    }
}

/// Did nobody take the call, or may somebody have heard it?
fn nobody(e: &ureq::Error) -> bool {
    match e {
        ureq::Error::HostNotFound | ureq::Error::ConnectionFailed | ureq::Error::Timeout(ureq::Timeout::Resolve | ureq::Timeout::Connect) => true,
        ureq::Error::Io(e) => e.kind() == std::io::ErrorKind::ConnectionRefused,
        _ => false,
    }
}

pub enum Stream {
    Plain(TcpStream),
    Tls(Box<StreamOwned<ClientConnection, TcpStream>>),
}
impl Read for Stream {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Stream::Plain(s) => s.read(into),
            Stream::Tls(s) => s.read(into),
        }
    }
}
impl Write for Stream {
    fn write(&mut self, from: &[u8]) -> std::io::Result<usize> {
        match self {
            Stream::Plain(s) => s.write(from),
            Stream::Tls(s) => s.write(from),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Stream::Plain(s) => s.flush(),
            Stream::Tls(s) => s.flush(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_authority_that_cannot_be_read_is_an_error_and_not_everyone() {
        assert!(Wire::new(Some("/nowhere/at/all.pem")).is_err());
        assert!(Wire::new(None).is_ok());
    }

    #[test]
    fn what_only_looks_leaves_here_with_its_body() {
        use std::io::{Read, Write};
        let there = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}/library/main/would", there.local_addr().unwrap());
        let heard = std::thread::spawn(move || {
            let (mut stream, mut said) = (there.accept().unwrap().0, Vec::new());
            while !said.ends_with(b"{\"days\":7}") {
                let mut some = [0; 1024];
                let n = stream.read(&mut some).unwrap();
                assert!(n > 0, "it ended early: {}", String::from_utf8_lossy(&said));
                said.extend_from_slice(&some[..n]);
            }
            stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\n\r\nok").unwrap();
            String::from_utf8(said).unwrap()
        });
        let answer = Wire::new(None).unwrap().request("QUERY", &at, &[("content-type".into(), "application/json".into())], b"{\"days\":7}", Duration::from_secs(5).into());
        assert!(answer.is_ok_and(|answer| answer.status == 200 && answer.body == b"ok"));
        assert!(heard.join().unwrap().starts_with("QUERY /library/main/would HTTP/1.1\r\n"));
    }
}
