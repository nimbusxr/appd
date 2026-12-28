//! Signatures, digests and ids on a node. The rules are the core's (framework/core/src/sign.rs), the same
//! ones the origin runs; what is added here needs this machine's own randomness, and says where
//! a node's key is kept. (Inside another program: inside/sign.rs.)
use crate::os;
use crate::store::{private, Db};
pub use appd_core::sign::*;

/// A new key for a node. It is made on the node and its secret half never leaves it.
pub fn new_key() -> Key {
    let mut seed = [0u8; 32];
    os::random(&mut seed).expect("this system has no source of randomness");
    Key::from_seed(seed)
}

/// This node's key: what it was handed, or the one in its own file, which only whoever runs
/// this program can read; made now, if there is none.
pub fn own_key(_: &Db, handed: Option<&str>, file: Option<String>) -> Result<Key, String> {
    if let Some(secret) = handed {
        return Key::from_secret(secret).ok_or_else(|| "the key this node was handed is not one".into());
    }
    let Some(file) = file else { return Ok(new_key()) };
    match std::fs::read_to_string(&file) {
        Ok(secret) if !secret.trim().is_empty() => {
            private(std::path::Path::new(&file)).map_err(|e| format!("{file}: {e}"))?;
            return Key::from_secret(secret.trim()).ok_or_else(|| format!("{file} is not a node's key"));
        }
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("{file}, this node's key, cannot be read: {e}")),
        _ => {}
    }
    let key = new_key();
    private(std::path::Path::new(&file)).and_then(|()| std::fs::write(&file, key.secret())).map_err(|e| format!("{file}: {e}"))?;
    Ok(key)
}

/// A random id in the shape of a UUID.
pub fn uuid() -> String {
    let mut rest = [0u8; 10];
    os::random(&mut rest).expect("this system has no source of randomness");
    appd_core::once::v7(os::now_ms(), &rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_key_signs_and_is_read_back_from_its_secret() {
        let key = new_key();
        let signature = key.sign("appd-node\n1\n/x");
        assert!(verify(&key.public(), "appd-node\n1\n/x", &signature));
        assert!(!verify(&new_key().public(), "appd-node\n1\n/x", &signature));
        assert_eq!(Key::from_secret(&key.secret()).unwrap().public(), key.public());
    }

    #[test]
    fn an_id_looks_like_a_uuid_and_is_new_each_time() {
        let (a, b) = (uuid(), uuid());
        assert_eq!(a.len(), 36);
        assert_ne!(a, b);
    }
}
