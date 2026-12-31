//! A line to a system that does not speak HTTP: what is said on it nobody reads here.
use crate::words::{Lost, lost};
use crate::{CONNECTS, Helper, Opened, TELLS_MOST, Tells, says};
use rustls::pki_types::ServerName;
use std::io;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, copy, split};
use tokio::net::TcpStream;
use tokio_rustls::{TlsConnector, client::TlsStream};

/// How long the other side has to end a line that this side has ended.
const ENDS: Duration = Duration::from_secs(5);

/// Reads what the line is to be opened with, opens it, and carries what is said until one of the two ends it.
pub(crate) async fn leads(helper: &Helper, mut line: impl AsyncRead + AsyncWrite + Unpin) {
    let Some((tells, first)) = told(&mut line).await else { return };
    let opened = match helper.knows(&tells) {
        Ok(known) => connected(&known, &tells.to).await.map(|there| (there, known)),
        Err(why) => Err(Opened { no: Some(why), there: true }),
    };
    let (said, there) = match opened { Ok(there) => (Opened { no: None, there: true }, Some(there)), Err(no) => (no, None) };
    if let Some(why) = &said.no { says(&format!("{}: {why}", tells.to)); }
    let mut all = serde_json::to_vec(&said).unwrap_or_default();
    all.push(b'\n');
    if line.write_all(&all).await.is_err() { return; }
    let Some((mut there, known)) = there else { let _ = line.shutdown().await; return };
    if !first.is_empty() && there.write_all(&first).await.is_err() { return; }
    if let Err(e) = carries(line, there).await {
        // (What broke off without a word is no news to whoever is told that it ended.)
        if let Lost::Refused(why) | Lost::Ours(why) = known.lost(&e) { says(&format!("{}: {why}", tells.to)); helper.ends(tells.id, why); }
    }
}

/// The first line of JSON, and what came right behind it.
async fn told(line: &mut (impl AsyncRead + Unpin)) -> Option<(Tells, Vec<u8>)> {
    let mut all = Vec::with_capacity(8 * 1024);
    loop {
        let from = all.len();
        if from > TELLS_MOST || line.read_buf(&mut all).await.ok()? == 0 { return None; }
        if let Some(at) = all[from..].iter().position(|b| *b == b'\n') {
            let rest = all.split_off(from + at + 1);
            return Some((serde_json::from_slice(&all).ok()?, rest));
        }
    }
}

async fn connected(known: &crate::Known, to: &str) -> Result<TlsStream<TcpStream>, Opened> {
    let nobody = |why: String| Opened { no: Some(why), there: false };
    let host = to.rsplit_once(':').map(|(host, _)| host.trim_matches(['[', ']'])).ok_or_else(|| nobody("it has no address".into()))?;
    let name = ServerName::try_from(host.to_string()).map_err(|_| nobody("its address has no name that a certificate could be for".into()))?;
    let late = |what: &str| nobody(format!("{what} took more than {} seconds", CONNECTS.as_secs()));
    let tcp = tokio::time::timeout(CONNECTS, TcpStream::connect(to)).await.map_err(|_| late("to connect"))?.map_err(|e| nobody(e.to_string()))?;
    let _ = tcp.set_nodelay(true);
    tokio::time::timeout(CONNECTS, TlsConnector::from(known.config.clone()).connect(name, tcp)).await.map_err(|_| Opened { there: true, ..late("to agree on how to encrypt") })?
        .map_err(|e| Opened { no: Some(match lost(&e, known.own, known.until.as_ref().map(|about| crate::over(about, crate::now_s()))) { Lost::Refused(why) | Lost::Ours(why) | Lost::Nobody(why) | Lost::Broken(why) => why }), there: true })
}

/// Both ways, until the other side ends it, or for a little longer than this side has.
async fn carries(line: impl AsyncRead + AsyncWrite, there: TlsStream<TcpStream>) -> io::Result<()> {
    let ((mut from, mut to), (mut hears, mut tells)) = (split(line), split(there));
    let mut up = std::pin::pin!(async { let _ = copy(&mut from, &mut tells).await; let _ = tells.shutdown().await; });
    let mut down = std::pin::pin!(async { let ended = copy(&mut hears, &mut to).await; let _ = to.shutdown().await; ended.map(|_| ()) });
    tokio::select! {
        ended = &mut down => ended,
        () = &mut up => tokio::time::timeout(ENDS, down).await.unwrap_or(Ok(())),
    }
}
