//! Signatures, digests and ids. A browser made the key this node signs with, and lets nobody have its
//! secret half: not this module, and no script in a page (WebCrypto, not extractable). A server's node
//! makes its own, once, and keeps it with everything else it keeps.
use super::os;
use crate::store::Db;
pub use appd_core::sign::{artifact_message, b64, bundle_message, digest, gone_message, lease_message, mesh_message, node_message, outcome_message, promise_message, replay_message, sha256hex, trust_message, unb64, verify, withdrawn_message};
use appd_core::sign::Key as Own;

#[link(wasm_import_module = "host")]
extern "C" {
    fn sign(message: *const u8, len: usize, into: *mut u8);
}

/// This node's key: a browser's, by its public half, or its own.
pub enum Key {
    Browsers(String),
    Own(Own),
}
impl Key {
    pub fn public(&self) -> String {
        match self {
            Key::Browsers(public) => public.clone(),
            Key::Own(key) => key.public(),
        }
    }
    pub fn sign(&self, message: &str) -> String {
        if let Key::Own(key) = self {
            return key.sign(message);
        }
        let mut signature = [0u8; 64];
        super::paused(|| unsafe { sign(message.as_ptr(), message.len(), signature.as_mut_ptr()) });
        b64(&signature)
    }
}

/// The key the browser says is its own; or this node's, made now if there is none.
pub fn own_key(db: &Db, browsers: Option<&str>, _: Option<String>) -> Result<Key, String> {
    if let Some(public) = browsers {
        return Ok(Key::Browsers(public.to_string()));
    }
    if let Some(secret) = db.meta("key") {
        return Own::from_secret(&secret).map(Key::Own).ok_or_else(|| "what this node kept as its key is not one".into());
    }
    let mut seed = [0u8; 32];
    os::random(&mut seed)?;
    let key = Own::from_seed(seed);
    db.set_meta("key", &key.secret());
    Ok(Key::Own(key))
}

/// A random id in the shape of a UUID.
pub fn uuid() -> String {
    let mut rest = [0u8; 10];
    let _ = os::random(&mut rest);
    appd_core::once::v7(os::now_ms(), &rest)
}
