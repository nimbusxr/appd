//! Why an encrypted connection does not come about, in words for whoever has to do something about it: the other side's certificate is not believed, or
//! ours is not. None of them has a part of a key or of a question in it.
use rustls::{AlertDescription as Says, CertificateError as Odd, Error};

/// What went wrong with a connection.
#[derive(Debug, Clone, PartialEq)]
pub enum Lost {
    /// The two did not come to trust each other, for this reason. So nothing of what was to be asked was read there.
    Refused(String),
    /// It was the certificate that we show, or may have been: with another one it may come about. Nothing was read there either.
    Ours(String),
    /// Nobody took the connection.
    Nobody(String),
    /// It was lost, and nobody knows what was read there until then.
    Broken(String),
}

/// `own`: whoever is asked was to show a certificate of an authority of the operator's own. `shows`: we show one, and why that one does not count
/// any more, if so.
pub fn lost(e: &(dyn std::error::Error + 'static), own: bool, shows: Option<Option<String>>) -> Lost {
    let mut at = Some(e);
    let mut last = e.to_string();
    let mut nobody = false;
    while let Some(e) = at {
        let within = e.downcast_ref::<std::io::Error>();
        if let Some(tls) = e.downcast_ref::<Error>() {
            let ours = shows.is_some() && matches!(tls, Error::AlertReceived(says) if of_ours(says));
            return refused(tls, own, shows).map_or_else(|| Lost::Broken(tls.to_string()), if ours { Lost::Ours } else { Lost::Refused });
        }
        nobody |= within.is_some_and(|e| matches!(e.kind(), std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::HostUnreachable | std::io::ErrorKind::NetworkUnreachable | std::io::ErrorKind::TimedOut));
        last = e.to_string();
        // (An error of the system's kind says what is around the one it was made of, and not that one.)
        at = within.and_then(|e| e.get_ref()).map(|e| e as &(dyn std::error::Error + 'static)).or_else(|| e.source());
    }
    if nobody { Lost::Nobody(last) } else { Lost::Broken(last) }
}

/// A name in a certificate, without what kind of name it is: `DnsName("library.example")`.
fn bare(name: &str) -> &str {
    name.split_once('(').map_or(name, |(_, it)| it.trim_end_matches(')').trim_matches('"'))
}

/// Does it say this of the certificate that it was shown?
fn of_ours(says: &Says) -> bool {
    matches!(says, Says::CertificateExpired | Says::CertificateRevoked | Says::UnknownCA | Says::BadCertificate | Says::UnsupportedCertificate | Says::CertificateUnknown
        | Says::AccessDenied | Says::CertificateRequired | Says::NoCertificate | Says::HandshakeFailure)
}
fn refused(e: &Error, own: bool, shows: Option<Option<String>>) -> Option<String> {
    let theirs = |why: &str| Some(why.to_string());
    // (One that was made by whoever shows it, and is not among those to be believed.)
    let itself = |odd: &Odd| matches!(odd, Odd::Other(_)) && format!("{odd:?}").contains("CaUsedAsEndEntity");
    match e {
        Error::InvalidCertificate(odd) => match odd {
            odd if own && (itself(odd) || matches!(odd, Odd::UnknownIssuer | Odd::BadSignature)) => theirs("its certificate is from none of your own authorities: `appd authorities` lists them, and `appd authority add <file>` adds one"),
            odd if itself(odd) || matches!(odd, Odd::UnknownIssuer | Odd::BadSignature) => theirs("its certificate is from no authority that this system trusts. If it is from one of your own, the composition says so: \"tls\": \"own\""),
            Odd::NotValidForName | Odd::NotValidForNameContext { .. } => theirs(&match odd {
                Odd::NotValidForNameContext { expected, presented } => format!("its certificate is for another name: it was asked as {}, and shows one for {}", expected.to_str(), if presented.is_empty() { "none".into() } else { presented.iter().map(|one| bare(one)).collect::<Vec<_>>().join(", ") }),
                _ => "its certificate is for another name".into(),
            }),
            Odd::Expired | Odd::ExpiredContext { .. } => theirs("its certificate has run out"),
            Odd::NotValidYet | Odd::NotValidYetContext { .. } => theirs("its certificate does not count yet"),
            Odd::Revoked => theirs("its certificate was withdrawn"),
            // (A Mac says it in its own words, where no authority that it trusts is behind one.)
            Odd::Other(why) if !own => Some(format!("this system does not believe its certificate ({}). If it is from one of your own authorities, the composition says so: \"tls\": \"own\"", why.0)),
            other => Some(format!("its certificate is not in order ({other})")),
        },
        Error::NoCertificatesPresented => theirs("it shows no certificate"),
        // What it says of ours. In TLS 1.3 it says so only once it was sent the first question, which it does not read then.
        Error::AlertReceived(says) => {
            let mine = |why: &str| Some(match &shows {
                None => "it wants to be shown a certificate, and the composition has none for it: certificate: { $secret: <name> }".into(),
                Some(over) => format!("it does not take the certificate that it was shown: {why}{}", over.as_ref().map(|it| format!(" ({it})")).unwrap_or_default()),
            });
            match says {
                Says::CertificateExpired => mine("it has run out"),
                Says::CertificateRevoked => mine("it was withdrawn"),
                Says::UnknownCA => mine("it does not know the authority that it is from"),
                Says::BadCertificate | Says::UnsupportedCertificate | Says::CertificateUnknown => mine("it is not in order there, or not from an authority that it trusts"),
                Says::AccessDenied => mine("whoever shows it may not come in there"),
                Says::CertificateRequired | Says::NoCertificate => mine("it says that there was none, so it is perhaps not of a kind that it asked for"),
                Says::HandshakeFailure => Some(if shows.is_some() { "it ended the connection while the two agreed on how to encrypt it: it takes none of the ways there are here (TLS 1.2 and 1.3), or not the certificate that it was shown".into() } else { "it ended the connection while the two agreed on how to encrypt it: it takes none of the ways there are here (TLS 1.2 and 1.3), or wants to be shown a certificate".into() }),
                Says::ProtocolVersion => theirs("it takes neither TLS 1.2 nor 1.3"),
                Says::UnrecognisedName => theirs("it is nobody by that name there"),
                _ => None,
            }
        }
        Error::InvalidMessage(_) | Error::InappropriateMessage { .. } => theirs("it does not encrypt at this port"),
        Error::PeerIncompatible(_) => theirs("it takes none of the ways to encrypt that there are here (TLS 1.2 and 1.3)"),
        _ => None,
    }
}
