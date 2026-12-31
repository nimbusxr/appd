//! Whom to believe where a composition says `tls: own`: the authorities that an operator added while everything runs, which come with each question, and
//! those in files on this machine, which are read again when they change.
use crate::certificate::{About, about, all, now_s, over};
use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::CryptoProvider;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::server::ParsedCertificate;
use rustls::{CertificateError, DigitallySignedStruct, Error, RootCertStore, SignatureScheme};
use serde::Serialize;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How often the files are looked at, while somebody asks for what is in them.
const LOOKS: Duration = Duration::from_secs(1);

/// An authority, and where it was found.
#[derive(Clone, Serialize)]
pub struct Authority {
    #[serde(flatten)]
    pub about: About,
    pub from: String,
    #[serde(skip)]
    pub cert: CertificateDer<'static>,
}
/// The authorities in a text (PEM), and why it is none that is to be believed.
pub fn authorities(text: &str, from: &str) -> Result<Vec<Authority>, String> {
    let found = all(text)?.into_iter().map(|cert| {
        // (What cannot be somebody's authority is found out here, and not once somebody asks.)
        RootCertStore::empty().add(cert.clone()).map_err(|_| "a certificate in it cannot be an authority's".to_string())?;
        Ok(Authority { about: about(&cert)?, from: from.into(), cert })
    }).collect::<Result<Vec<_>, String>>()?;
    if found.is_empty() { return Err("there is no certificate in it: an authority's is text, from the line -----BEGIN CERTIFICATE----- to the line -----END CERTIFICATE----- (PEM)".into()); }
    Ok(found)
}

/// The authorities in files, as they were when all of them were last in order.
#[derive(Default)]
pub struct Files {
    /// Each a file, or a folder of them.
    named: Vec<PathBuf>,
    /// Whether one that is not there is none.
    may_lack: bool,
    /// What an operator calls the place, where what is read is a copy of it.
    copy_of: Option<String>,
    had: Mutex<Had>,
}
#[derive(Default, Clone)]
struct Had {
    looked: Option<Instant>,
    /// What tells one state of the files from another.
    marks: Vec<(PathBuf, Mark)>,
    all: Arc<Vec<Authority>>,
    problem: Option<String>,
}
/// Of a file: its number, how long it is, and when it was changed. None: it is not there.
type Mark = Option<(u64, u64, i64, i64)>;

impl Files {
    /// An error: what is there at the beginning is not in order.
    pub fn of(named: Vec<PathBuf>) -> Result<Files, String> {
        let files = Files { named, ..Files::default() };
        let (_, problem) = files.now();
        match problem { Some(why) => Err(why), None => Ok(files) }
    }
    /// On a server, which goes on with what else it does: one of them may not be there, and what is wrong with them is only said.
    /// `copy_of`: where they are for whoever put them there, if this is a copy (framework/server/keeper.sh says why).
    pub fn on_a_server(named: Vec<PathBuf>, copy_of: Option<String>) -> Files {
        let files = Files { named, may_lack: true, copy_of, had: Mutex::default() };
        if let (_, Some(why)) = files.now() { crate::says(&why); }
        files
    }
    /// What is in them, and what is wrong with them now, in which case it is what was in them before.
    pub fn now(&self) -> (Arc<Vec<Authority>>, Option<String>) {
        if self.named.is_empty() { return Default::default(); }
        let mut had = self.had.lock().unwrap_or_else(|e| e.into_inner());
        if had.looked.is_none_or(|at| at.elapsed() >= LOOKS) {
            let first = had.looked.is_none();
            had.looked = Some(Instant::now());
            let marks = self.marks();
            if first || marks != had.marks {
                match self.read(&marks) {
                    Ok(all) => {
                        if !first { crate::says(&format!("the authorities of your own were read again: {}", if all.is_empty() { "there are none".into() } else { all.iter().map(|one| one.about.name.clone()).collect::<Vec<_>>().join(", ") })); }
                        (had.all, had.problem) = (Arc::new(all), None);
                    }
                    Err(why) => {
                        let why = format!("{why}{}", if first { "" } else { ". Until that is in order, those count that were there before" });
                        if !first { crate::says(&why); }
                        had.problem = Some(why);
                    }
                }
                had.marks = marks;
            }
        }
        (had.all.clone(), had.problem.clone())
    }
    fn marks(&self) -> Vec<(PathBuf, Mark)> {
        let mark = |file: &PathBuf| std::fs::metadata(file).ok().map(|it| (it.ino(), it.len(), it.mtime(), it.mtime_nsec()));
        self.named.iter().flat_map(|named| {
            let Ok(inside) = std::fs::read_dir(named) else { return vec![(named.clone(), mark(named))] };
            // (Beside what is meant Kubernetes has folders in one, whose names begin with dots.)
            let mut files: Vec<PathBuf> = inside.flatten().filter(|one| !one.file_name().to_string_lossy().starts_with('.')).map(|one| one.path()).filter(|path| !path.is_dir()).collect();
            files.sort();
            files.into_iter().map(|file| { let mark = mark(&file); (file, mark) }).collect()
        }).collect()
    }
    fn read(&self, marks: &[(PathBuf, Mark)]) -> Result<Vec<Authority>, String> {
        let mut found = Vec::new();
        let there: Vec<_> = marks.iter().filter(|(_, mark)| !self.may_lack || mark.is_some()).collect();
        for (file, _) in &there {
            let name = self.copy_of.clone().unwrap_or_else(|| file.display().to_string());
            let text = std::fs::read(file).map_err(|e| format!("{name} cannot be read: {e}"))?;
            // (In a folder there may be something else as well.)
            let text = String::from_utf8_lossy(&text);
            if text.contains("-----BEGIN CERTIFICATE-----") { found.extend(authorities(&text, &name).map_err(|why| format!("{name}: {why}"))?); }
        }
        if found.is_empty() && !there.is_empty() { return Err(format!("there is no certificate in {}", self.copy_of.clone().unwrap_or_else(|| self.named.iter().map(|it| it.display().to_string()).collect::<Vec<_>>().join(", ")))); }
        Ok(found)
    }
}

/// Believes whoever shows a certificate that is from one of these authorities, or is one of them itself: that is how a system is told that has made its
/// certificate by itself.
#[derive(Debug)]
pub struct Own {
    these: Vec<CertificateDer<'static>>,
    /// None: there is no authority that still counts.
    from: Option<Arc<WebPkiServerVerifier>>,
    provider: Arc<CryptoProvider>,
}
impl Own {
    pub fn new(all: &[Authority], provider: Arc<CryptoProvider>) -> Own {
        let now = now_s();
        let these: Vec<_> = all.iter().filter(|one| over(&one.about, now).is_none()).map(|one| one.cert.clone()).collect();
        let mut roots = RootCertStore::empty();
        roots.add_parsable_certificates(these.iter().cloned());
        let from = WebPkiServerVerifier::builder_with_provider(roots.into(), provider.clone()).build().ok();
        Own { these, from, provider }
    }
}
impl ServerCertVerifier for Own {
    fn verify_server_cert(&self, shown: &CertificateDer<'_>, between: &[CertificateDer<'_>], name: &ServerName<'_>, ocsp: &[u8], now: UnixTime) -> Result<ServerCertVerified, Error> {
        if self.these.iter().any(|one| one.as_ref() == shown.as_ref()) {
            let at = i64::try_from(now.as_secs()).unwrap_or(i64::MAX);
            let about = about(shown).map_err(|_| Error::InvalidCertificate(CertificateError::BadEncoding))?;
            if about.until_s <= at { return Err(CertificateError::Expired.into()); }
            if about.from_s > at { return Err(CertificateError::NotValidYet.into()); }
            rustls::client::verify_server_name(&ParsedCertificate::try_from(shown)?, name)?;
            return Ok(ServerCertVerified::assertion());
        }
        self.from.as_ref().ok_or(Error::InvalidCertificate(CertificateError::UnknownIssuer))?.verify_server_cert(shown, between, name, ocsp, now)
    }
    fn verify_tls12_signature(&self, message: &[u8], cert: &CertificateDer<'_>, signed: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        rustls::crypto::verify_tls12_signature(message, cert, signed, &self.provider.signature_verification_algorithms)
    }
    fn verify_tls13_signature(&self, message: &[u8], cert: &CertificateDer<'_>, signed: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        rustls::crypto::verify_tls13_signature(message, cert, signed, &self.provider.signature_verification_algorithms)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider.signature_verification_algorithms.supported_schemes()
    }
}
