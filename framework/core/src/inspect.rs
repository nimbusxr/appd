//! Static inspection of a component binary, before it is stored and long before it runs.
//!
//! A component must export `memory` and `appd_handle` and may import only the five appd
//! functions. This reads the module's import and export sections directly; nothing is compiled.
use std::collections::BTreeMap;

const ALLOWED: [&str; 5] = ["input_len", "input_read", "output", "call", "result_read"];

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn byte(&mut self) -> Result<u8, String> {
        let b = *self.bytes.get(self.at).ok_or("unexpected end of module")?;
        self.at += 1;
        Ok(b)
    }
    fn u32(&mut self) -> Result<u32, String> {
        let (mut result, mut shift) = (0u64, 0u32);
        loop {
            let b = self.byte()?;
            result |= u64::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                return Ok(result as u32);
            }
            shift += 7;
            if shift > 35 {
                return Err("malformed number".into());
            }
        }
    }
    fn name(&mut self) -> Result<String, String> {
        let length = self.u32()? as usize;
        let end = self.at.checked_add(length).filter(|end| *end <= self.bytes.len()).ok_or("unexpected end of module")?;
        let text = String::from_utf8_lossy(&self.bytes[self.at..end]).into_owned();
        self.at = end;
        Ok(text)
    }
}

/// A reason the binary is not an acceptable component, or none if it is one.
pub fn inspect(bytes: &[u8]) -> Option<String> {
    match read(bytes) {
        Ok(problem) => problem,
        Err(e) => Some(format!("unreadable module: {e}")),
    }
}

fn read(bytes: &[u8]) -> Result<Option<String>, String> {
    if bytes.len() < 8 || bytes[..4] != [0x00, 0x61, 0x73, 0x6d] {
        return Ok(Some("not a WebAssembly module".into()));
    }
    if bytes[4..8] != [1, 0, 0, 0] {
        return Ok(Some("not a core WebAssembly module (version 1)".into()));
    }
    let mut r = Reader { bytes, at: 8 };
    let mut exports = BTreeMap::new();
    while r.at < bytes.len() {
        let id = r.byte()?;
        let size = r.u32()? as usize;
        let end = r.at + size;
        if id == 2 {
            for _ in 0..r.u32()? {
                let (module, field, kind) = (r.name()?, r.name()?, r.byte()?);
                if module != "appd" || kind != 0 || !ALLOWED.contains(&field.as_str()) {
                    return Ok(Some(format!("imports {module}.{field}; a component may import only appd.{{{}}}", ALLOWED.join(", "))));
                }
                r.u32()?;
            }
        } else if id == 7 {
            for _ in 0..r.u32()? {
                let name = r.name()?;
                let kind = r.byte()?;
                if name.starts_with("$appd_") {
                    return Ok(Some(format!("exports {name}: what begins with $appd_ is the host's own")));
                }
                exports.insert(name, kind);
                r.u32()?;
            }
        }
        r.at = end;
    }
    if exports.get("appd_handle") != Some(&0) {
        return Ok(Some("does not export the function appd_handle".into()));
    }
    if exports.get("memory") != Some(&2) {
        return Ok(Some("does not export its memory".into()));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_not_a_module_is_refused() {
        assert_eq!(inspect(b"hello"), Some("not a WebAssembly module".into()));
        assert_eq!(inspect(&[0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]), Some("does not export the function appd_handle".into()));
    }

    #[test]
    fn it_imports_nothing_but_the_five() {
        let with = |name: &str| inspect(&wat::parse_str(format!("(module (import \"appd\" \"{name}\" (func)) (memory (export \"memory\") 1) (func (export \"appd_handle\")))")).unwrap());
        assert_eq!(with("call"), None);
        // Not even what is added to its code when it is loaded (limits.rs).
        assert_eq!(with(crate::limits::TURN).unwrap(), "imports appd.$appd_turn; a component may import only appd.{input_len, input_read, output, call, result_read}");
    }

    #[test]
    fn it_exports_nothing_under_a_name_of_the_hosts() {
        for name in [crate::limits::LEFT, crate::limits::FULL, crate::limits::TURN] {
            let of = format!("(module (memory (export \"memory\") 1) (func (export \"appd_handle\")) (func (export \"{name}\")))");
            assert_eq!(inspect(&wat::parse_str(of).unwrap()).unwrap(), format!("exports {name}: what begins with $appd_ is the host's own"));
        }
    }
}
