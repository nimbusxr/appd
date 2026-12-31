//! Signatures: Ed25519, with keys and signatures written in base64.
//!
//! Each thing that is signed begins with a line saying what it is, so a signature made for one
//! can never be taken for another:
//!
//!   appd-artifact   a team signs a component artifact it built
//!   appd-trust      the operator signs which teams, and which origin, an application trusts
//!   appd-bundle     the origin signs what it sends a node to run
//!   appd-grant      the origin signs who a person is, for a node that cannot ask it
//!   appd-node       a node signs a request it makes of the origin
//!   appd-replay     a node signs a request someone made while it could not reach the origin
//!   appd-outcome    the origin signs what became of a request that another node carried
//!   appd-mesh       a node signs what it says to another
//!   appd-lease      the origin signs which numbers a node may hand out
//!   appd-question   the origin signs what a component asks of another application
//!   appd-pass       the origin signs that an account is signed in on a device, for others to see
//!   appd-record     the origin signs its copy of a record that is a person's own, for their device
//!   appd-consent    a device signs what it shows of its person, what for, and for how long
//!   appd-enrolled   the origin signs that a node is one the operator enrolled
//!   appd-gone       the origin signs that the operator removed a node: it lets go of everything
//!   appd-withdrawn  the origin signs, for an enrolled node, which passes were withdrawn lately
//!   appd-slip       a node signs its account of what it did for someone
//!   appd-promise    an enrolled node signs what a change it passes on is to be given
//!
//! Nothing here reads a clock or a source of randomness: a key is made from a seed its host
//! supplies.
use base64::Engine as _;
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use hmac::{Hmac, KeyInit, Mac};
use serde_json::Value;
use sha2::{Digest, Sha256};

pub fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

pub fn unb64(text: &str) -> Option<Vec<u8>> {
    base64::engine::general_purpose::STANDARD.decode(text.trim()).ok()
}

pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

pub fn sha256hex(bytes: &[u8]) -> String {
    sha256(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// A key for one purpose, made from a secret.
pub fn derive(secret: &[u8], salt: &[u8], what: &[u8]) -> [u8; 32] {
    let mut key = [0u8; 32];
    hkdf::Hkdf::<Sha256>::new(Some(salt), secret).expand(what, &mut key).expect("32 bytes can be had");
    key
}

/// What only somebody with this key can say of these parts, one after the other.
pub fn mac(key: &[u8; 32], parts: &[&[u8]]) -> [u8; 32] {
    over(key, parts).finalize().into_bytes().into()
}
/// Did somebody with this key say this of these parts?
pub fn is_mac(key: &[u8; 32], parts: &[&[u8]], said: &[u8]) -> bool {
    over(key, parts).verify_slice(said).is_ok()
}
fn over(key: &[u8; 32], parts: &[&[u8]]) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("a key of any length will do");
    for part in parts {
        // (With its length, or the end of one could be the beginning of the next.)
        mac.update(&(part.len() as u64).to_be_bytes());
        mac.update(part);
    }
    mac
}

/// Is this the public half of a key that something can be signed with?
pub fn is_key(key: &str) -> bool {
    unb64(key).and_then(|key| <[u8; 32]>::try_from(key.as_slice()).ok()).and_then(|key| VerifyingKey::from_bytes(&key).ok()).is_some_and(|key| !key.is_weak())
}

/// Is `signature` this key's signature of `message`? Anything unreadable is simply not one.
pub fn verify(key: &str, message: &str, signature: &str) -> bool {
    let (Some(key), Some(signature)) = (unb64(key), unb64(signature)) else { return false };
    let (Ok(key), Ok(signature)) = (<[u8; 32]>::try_from(key.as_slice()), <[u8; 64]>::try_from(signature.as_slice())) else { return false };
    let Ok(key) = VerifyingKey::from_bytes(&key) else { return false };
    key.verify_strict(message.as_bytes(), &Signature::from_bytes(&signature)).is_ok()
}

/// A key pair. Its secret half is 32 bytes, written in base64, and never leaves its host.
pub struct Key(SigningKey);

impl Key {
    pub fn from_seed(seed: [u8; 32]) -> Key {
        Key(SigningKey::from_bytes(&seed))
    }
    pub fn from_secret(secret: &str) -> Option<Key> {
        Some(Key::from_seed(<[u8; 32]>::try_from(unb64(secret)?.as_slice()).ok()?))
    }
    pub fn secret(&self) -> String {
        b64(&self.0.to_bytes())
    }
    /// Another secret, made from this one, for one purpose. It says nothing of this one, nor of those
    /// for other purposes.
    pub fn derive(&self, what: &[u8]) -> [u8; 32] {
        derive(&self.0.to_bytes(), &[], what)
    }
    pub fn public(&self) -> String {
        b64(&self.0.verifying_key().to_bytes())
    }
    pub fn sign(&self, message: &str) -> String {
        b64(&self.0.sign(message.as_bytes()).to_bytes())
    }
}

/// JSON with object keys in sorted order and nothing between its parts, so a manifest hashes
/// the same however it was written, and the same in every language that writes it this way
/// (the command-line tool does, in JavaScript: a whole number is written without a fraction).
pub fn canonical(value: &Value) -> String {
    let mut out = String::new();
    write(value, &mut out);
    out
}

fn write(value: &Value, out: &mut String) {
    match value {
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(item, out);
            }
            out.push(']');
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (i, key) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&Value::String(key.clone()).to_string());
                out.push(':');
                write(&map[key], out);
            }
            out.push('}');
        }
        Value::Number(n) => match n.as_f64() {
            Some(f) if n.is_f64() && f.fract() == 0.0 && f.abs() < 9_007_199_254_740_992.0 => out.push_str(&(f as i64).to_string()),
            _ => out.push_str(&n.to_string()),
        },
        other => out.push_str(&other.to_string()),
    }
}

/// An artifact's digest: the hash of its manifest (canonical, and a newline) and its binary
/// together. All of it: of a part, somebody could make two artifacts that have the same.
pub fn digest(manifest: &str, wasm: &[u8]) -> String {
    let mut both = manifest.as_bytes().to_vec();
    both.push(b'\n');
    both.extend_from_slice(wasm);
    sha256hex(&both)
}

/// What a team signs when it signs an artifact: its name and version, and the hashes of its
/// manifest (canonical) and of its binary.
pub fn artifact_message(name: &str, version: &str, manifest: &str, wasm: &[u8]) -> String {
    format!("appd-artifact\n{name}@{version}\n{}\n{}", sha256hex(manifest.as_bytes()), sha256hex(wasm))
}

/// What an enrolled node signs when it says what a change it passes on is to be given.
pub fn promise_message(scope: &str, key: &str, promise: &str) -> String {
    format!("appd-promise\n{scope}\n{key}\n{promise}")
}

/// What a node signs when it asks the origin for something, or passes on what somebody asks:
/// all of it, but for who is asking.
pub fn node_message(time: u64, method: &str, path: &str, body: &[u8]) -> String {
    format!("appd-node\n{time}\n{method}\n{path}\n{}", sha256hex(body))
}

/// What a host signs when one of its components asks a system outside something that is to know
/// who asks (`"auth": "signed"`): for whom the question is, and all of it.
pub fn question_message(time: u64, name: &str, component: &str, person: &str, host: &str, path: &str, body: &str) -> String {
    format!("appd-question\n{}", serde_json::json!([time, name, component, person, host, path, sha256hex(body.as_bytes())]))
}

/// The origin's word to a node that the operator removed it.
pub fn gone_message(payload: &str) -> String {
    format!("appd-gone\n{payload}")
}

/// What a node signs when it sends a request someone made while it was cut off. `presented`:
/// what somebody's own node showed for it, as it is sent; most have none.
pub fn replay_message(id: &str, made_at: u64, method: &str, path: &str, body: &str, inputs: &str, presented: &str) -> String {
    let shown = if presented.is_empty() { String::new() } else { format!("\n{}", sha256hex(presented.as_bytes())) };
    format!("appd-replay\n{id}\n{made_at}\n{method}\n{path}\n{}\n{}{shown}", sha256hex(body.as_bytes()), sha256hex(inputs.as_bytes()))
}

pub fn trust_message(payload: &str) -> String {
    format!("appd-trust\n{payload}")
}

pub fn bundle_message(payload: &str) -> String {
    format!("appd-bundle\n{}", sha256hex(payload.as_bytes()))
}

/// What one node says to another.
pub fn mesh_message(payload: &str) -> String {
    format!("appd-mesh\n{}", sha256hex(payload.as_bytes()))
}

/// What became of a request that another node carried to the origin.
pub fn outcome_message(payload: &str) -> String {
    format!("appd-outcome\n{}", sha256hex(payload.as_bytes()))
}

pub fn lease_message(payload: &str) -> String {
    format!("appd-lease\n{payload}")
}

pub fn grant_message(payload: &str) -> String {
    format!("appd-grant\n{payload}")
}

pub fn pass_message(payload: &str) -> String {
    format!("appd-pass\n{payload}")
}

pub fn record_message(payload: &str) -> String {
    format!("appd-record\n{}", sha256hex(payload.as_bytes()))
}

pub fn consent_message(payload: &str) -> String {
    format!("appd-consent\n{}", sha256hex(payload.as_bytes()))
}

pub fn enrolment_message(payload: &str) -> String {
    format!("appd-enrolled\n{payload}")
}

pub fn withdrawn_message(payload: &str) -> String {
    format!("appd-withdrawn\n{}", sha256hex(payload.as_bytes()))
}

pub fn slip_message(payload: &str) -> String {
    format!("appd-slip\n{}", sha256hex(payload.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_signature_is_checked_against_the_key_and_the_message() {
        let key = Key::from_seed([7; 32]);
        let signature = key.sign("appd-node\n1\n/x");
        assert!(verify(&key.public(), "appd-node\n1\n/x", &signature));
        assert!(!verify(&key.public(), "appd-node\n2\n/x", &signature));
        assert!(!verify(&Key::from_seed([8; 32]).public(), "appd-node\n1\n/x", &signature));
        assert!(!verify("not a key", "appd-node\n1\n/x", &signature));
        assert_eq!(Key::from_secret(&key.secret()).unwrap().public(), key.public());
    }

    #[test]
    fn canonical_json_sorts_keys_and_writes_whole_numbers_plainly() {
        let value = json!({ "b": [1, 2.0, "x\"y"], "a": { "z": null, "y": true }, "c": 1.5 });
        assert_eq!(canonical(&value), r#"{"a":{"y":true,"z":null},"b":[1,2,"x\"y"],"c":1.5}"#);
    }
}
