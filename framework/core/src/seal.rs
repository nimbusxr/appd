//! Something only one key's holder can read, also when somebody has a quantum computer one day.
//!
//! A node that cannot reach the origin may reach another node that can. It hands that node the
//! requests it is waiting to send, sealed for the origin: the node that carries them can read
//! nothing of them, not the session they were made under and not what they say, and cannot
//! change them (each is also signed by the node that took it: see `replay`). What became of each
//! travels back the same way, and only the node that made it can read it.
//!
//! Whoever carries something may keep it, and read it when X25519 is broken. So what is sealed is
//! sealed with X-Wing: X25519 and ML-KEM-768 together, and both have to be broken. The key for it
//! is made from the host's own secret, and its public half is given out under the host's signature.
//!
//! In what it seals, a node also says under which key it wants the answer, one for each request. A
//! symmetric key of 256 bits is enough for that, and nobody has to be told the node's sealing key.
//!
//! The first byte of everything here says how it was made, so that the next way is a new number.
//! (1 was X25519 alone.) The random bytes are the caller's to supply: nothing here reads a source
//! of randomness, and the same ones must never be used twice.
use crate::sign::{b64, sha256, unb64, Key};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use x_wing::{Ciphertext, Decapsulate, Decapsulator, DecapsulationKey, EncapsulationKey, KeyExport};

const XWING: u8 = 2;
const ANSWER: u8 = 3;

/// The message's key is used once, so the nonce need not vary.
fn cipher(secret: &[u8], salt: &[u8], what: &[u8]) -> Option<ChaCha20Poly1305> {
    ChaCha20Poly1305::new_from_slice(&crate::sign::derive(secret, salt, what)).ok()
}

fn mine(key: &Key) -> DecapsulationKey {
    DecapsulationKey::from(key.derive(b"appd-seal-key"))
}

/// What others need to seal for this key's holder.
pub fn public(key: &Key) -> String {
    let mut out = vec![XWING];
    out.extend_from_slice(&mine(key).encapsulation_key().to_bytes());
    b64(&out)
}

/// Seal `text` for the holder of `to` (see [`public`]).
pub fn seal(to: &str, text: &[u8], entropy: [u8; 64]) -> Option<String> {
    let to = unb64(to)?;
    let (XWING, key) = (*to.first()?, to.get(1..)?) else { return None };
    let (sent, shared) = EncapsulationKey::try_from(key).ok()?.encapsulate_deterministic(&entropy.into());
    let mut out = vec![XWING];
    out.extend_from_slice(&sent);
    out.extend_from_slice(&cipher(&shared, &[], b"appd-seal")?.encrypt(&Nonce::default(), text).ok()?);
    Some(b64(&out))
}

/// Read what was sealed for this key. Anything else, or anything changed on the way, is nothing.
pub fn unseal(key: &Key, sealed: &str) -> Option<Vec<u8>> {
    let bytes = unb64(sealed)?;
    let (XWING, sent, text) = (*bytes.first()?, bytes.get(1..1 + x_wing::CIPHERTEXT_SIZE)?, bytes.get(1 + x_wing::CIPHERTEXT_SIZE..)?) else { return None };
    let shared = mine(key).decapsulate(&Ciphertext::try_from(sent).ok()?);
    cipher(&shared, &[], b"appd-seal")?.decrypt(&Nonce::default(), text).ok()
}

/// The key under which this key's holder wants to be told what became of its request `id`.
pub fn answer_key(key: &Key, id: &str) -> String {
    b64(&key.derive(format!("appd-answer-key\n{id}").as_bytes()))
}

/// Seal what became of request `id`. The outside says which request it is, to whoever knows its id.
pub fn answer(under: &str, id: &str, text: &[u8], salt: [u8; 32]) -> Option<String> {
    let (under, tag) = (unb64(under).filter(|k| k.len() == 32)?, sha256(id.as_bytes()));
    let mut out = vec![ANSWER];
    out.extend_from_slice(&tag);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&cipher(&under, &salt, b"appd-answer")?.encrypt(&Nonce::default(), Payload { msg: text, aad: &tag }).ok()?);
    Some(b64(&out))
}

/// Of which of these requests this is the answer, and what it says.
pub fn read_answer<'a>(key: &Key, ids: impl Iterator<Item = &'a str>, sealed: &str) -> Option<Vec<u8>> {
    let bytes = unb64(sealed)?;
    let (ANSWER, tag, salt, text) = (*bytes.first()?, bytes.get(1..33)?, bytes.get(33..65)?, bytes.get(65..)?) else { return None };
    let id = { ids }.find(|id| sha256(id.as_bytes()) == *tag)?;
    cipher(&unb64(&answer_key(key, id))?, salt, b"appd-answer")?.decrypt(&Nonce::default(), Payload { msg: text, aad: tag }).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each byte changed, one after the other: nothing of it may be read.
    fn any_change(sealed: &str, reads: impl Fn(&str) -> bool) {
        let whole = unb64(sealed).unwrap();
        for i in (0..whole.len()).step_by(7).chain([0, whole.len() - 1]) {
            let mut changed = whole.clone();
            changed[i] ^= 1;
            assert!(!reads(&b64(&changed)), "byte {i}");
        }
        assert!(!reads(&b64(&whole[..whole.len() - 1])) && !reads(&b64(&whole[..20])) && !reads(""));
    }

    #[test]
    fn only_the_one_it_was_sealed_for_can_read_it() {
        let (origin, carrier) = (Key::from_seed([1; 32]), Key::from_seed([2; 32]));
        let sealed = seal(&public(&origin), b"authorization: Bearer key-ada", [9; 64]).unwrap();
        assert_eq!(unseal(&origin, &sealed).unwrap(), b"authorization: Bearer key-ada");
        assert!(unseal(&carrier, &sealed).is_none());
        any_change(&sealed, |s| unseal(&origin, s).is_some());
        // The key a host signs with is not one to seal for.
        assert!(seal(&origin.public(), b"x", [9; 64]).is_none());
    }

    #[test]
    fn only_the_one_that_asked_can_read_the_answer() {
        let (node, carrier) = (Key::from_seed([3; 32]), Key::from_seed([2; 32]));
        let told = answer(&answer_key(&node, "r2"), "r2", b"201", [7; 32]).unwrap();
        assert_eq!(read_answer(&node, ["r1", "r2"].into_iter(), &told).unwrap(), b"201");
        assert!(read_answer(&node, ["r1"].into_iter(), &told).is_none());
        assert!(read_answer(&carrier, ["r1", "r2"].into_iter(), &told).is_none());
        // Somebody who knows another request's key cannot answer this one with it.
        let other = answer(&answer_key(&node, "r1"), "r2", b"500", [7; 32]).unwrap();
        assert!(read_answer(&node, ["r1", "r2"].into_iter(), &other).is_none());
        any_change(&told, |s| read_answer(&node, ["r1", "r2"].into_iter(), s).is_some());
    }
}
