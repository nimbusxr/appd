//! What was compiled, kept for the next start of an app (ADR 55).
//!
//! It is run as it is: nothing looks at what it does, as something looks at a component. So it is taken back only
//! where it says, by a key that no file has, that this node wrote it: a phone keeps that key (its Keychain, its
//! Keystore), and hands it to the node inside its app. A node that keeps its own key in a file beside what it
//! stores keeps nothing here: whoever could change the one could read the other.
//!
//! None of it is needed. What is not there, not whole, or made by another version of the compiler is compiled
//! again, and nobody is told. The folder is the app's for caches: in no backup, and the system empties it.
use appd_core::sign::{is_mac, mac, sha256hex, Key};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

const MAC: usize = 32;

pub struct Kept {
    folder: PathBuf,
    key: [u8; 32],
    /// Who writes here does it one after the other.
    writes: Mutex<()>,
}

impl Kept {
    pub fn new(folder: PathBuf, key: &Key) -> Kept {
        Kept { folder, key: key.derive(b"appd compiled"), writes: Mutex::default() }
    }
    /// (The origin says what a digest is: it is nothing to make a path of.)
    fn file(&self, digest: &str) -> PathBuf {
        self.folder.join(sha256hex(digest.as_bytes()))
    }

    /// What `compiler` made of the component with this digest, if this node kept it and nobody changed it since.
    pub fn code(&self, digest: &str, compiler: &[u8]) -> Option<Vec<u8>> {
        let mut code = fs::read(self.file(digest)).ok()?;
        let said = code.split_off(code.len().checked_sub(MAC)?);
        is_mac(&self.key, &[digest.as_bytes(), compiler, &code], &said).then_some(code)
    }

    /// Where it cannot be written (a full disk), it is not kept. Is it?
    pub fn keep(&self, digest: &str, compiler: &[u8], mut code: Vec<u8>) -> bool {
        let _one = self.writes.lock().unwrap();
        let said = mac(&self.key, &[digest.as_bytes(), compiler, &code]);
        code.extend(said);
        let (file, part) = (self.file(digest), self.folder.join("part"));
        let written = fs::create_dir_all(&self.folder).and_then(|()| fs::write(&part, code)).and_then(|()| fs::rename(&part, file));
        if written.is_err() {
            let _ = fs::remove_file(part);
        }
        written.is_ok()
    }

    /// Everything but these goes.
    pub fn only<'a>(&self, digests: impl Iterator<Item = &'a str>) {
        let _one = self.writes.lock().unwrap();
        let wanted: Vec<PathBuf> = digests.map(|digest| self.file(digest)).collect();
        for file in fs::read_dir(&self.folder).into_iter().flatten().flatten().map(|entry| entry.path()) {
            if !wanted.contains(&file) {
                let _ = fs::remove_file(file);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_kept_comes_back_only_as_it_was_and_to_whom_it_belongs() {
        let folder = std::env::temp_dir().join(format!("appd-kept-{}", std::process::id()));
        let (mine, other) = (Kept::new(folder.clone(), &Key::from_seed([1; 32])), Kept::new(folder.clone(), &Key::from_seed([2; 32])));
        assert_eq!(mine.code("a", b"one"), None);
        assert!(mine.keep("a", b"one", b"code".to_vec()));
        assert_eq!(mine.code("a", b"one").as_deref(), Some(&b"code"[..]));
        // Another version of the compiler, another phone's key, the code of another component.
        assert_eq!(mine.code("a", b"two"), None);
        assert_eq!(other.code("a", b"one"), None);
        fs::copy(mine.file("a"), mine.file("b")).unwrap();
        assert_eq!(mine.code("b", b"one"), None);
        // One bit, half a file, an empty one.
        let whole = fs::read(mine.file("a")).unwrap();
        for at in 0..whole.len() {
            let mut changed = whole.clone();
            changed[at] ^= 1;
            fs::write(mine.file("a"), changed).unwrap();
            assert_eq!(mine.code("a", b"one"), None);
            fs::write(mine.file("a"), &whole[..at]).unwrap();
            assert_eq!(mine.code("a", b"one"), None);
        }
        mine.keep("a", b"one", b"anew".to_vec());
        assert_eq!(mine.code("a", b"one").as_deref(), Some(&b"anew"[..]));
        mine.only(["a"].into_iter());
        assert!(!mine.file("b").exists() && mine.file("a").exists());
        mine.only([].into_iter());
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 0);
        fs::remove_dir(&folder).unwrap();
        // A folder that cannot be: nothing is kept, and nothing is said.
        let nowhere = Kept::new("/dev/null/kept".into(), &Key::from_seed([1; 32]));
        assert!(!nowhere.keep("a", b"one", b"code".to_vec()));
        assert_eq!(nowhere.code("a", b"one"), None);
    }
}
