//! Minimal semantic-version matching for capability contracts.
//! Supports: "*", exact "1.2.3", "^1.2.3", "~1.2.3", comparators (>=, >, <=, <, =),
//! space-separated conjunctions and "||" alternatives. No prerelease tags.

type V = [u64; 3];

fn number(text: &str) -> Option<u64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

pub fn parse_version(text: &str) -> Option<V> {
    let parts: Vec<&str> = text.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    Some([number(parts[0])?, number(parts[1])?, number(parts[2])?])
}

/// A term such as ">=1.2" as (operator, base version); the version may leave out minor and patch.
fn parse_term(term: &str) -> Option<(&str, V)> {
    let (op, rest) = ["^", "~", ">=", "<=", ">", "<", "="].iter().find_map(|op| term.strip_prefix(op).map(|rest| (*op, rest))).unwrap_or(("=", term));
    let parts: Vec<&str> = rest.trim_start().split('.').collect();
    if parts.is_empty() || parts.len() > 3 {
        return None;
    }
    let mut base = [0; 3];
    for (i, part) in parts.iter().enumerate() {
        base[i] = number(part)?;
    }
    Some((op, base))
}

fn match_one(v: V, term: &str) -> bool {
    if term == "*" || term.is_empty() {
        return true;
    }
    let Some((op, base)) = parse_term(term) else { return false };
    match op {
        "=" => v == base,
        ">=" => v >= base,
        "<=" => v <= base,
        ">" => v > base,
        "<" => v < base,
        "~" => v >= base && v[0] == base[0] && v[1] == base[1],
        "^" => {
            if v < base {
                false
            } else if base[0] > 0 {
                v[0] == base[0]
            } else if base[1] > 0 {
                v[0] == 0 && v[1] == base[1]
            } else {
                v[0] == 0 && v[1] == 0 && v[2] == base[2]
            }
        }
        _ => false,
    }
}

/// Does `version` satisfy `range`? An unparseable version satisfies only "*".
pub fn satisfies(version: &str, range: &str) -> bool {
    match parse_version(version) {
        None => range.trim() == "*",
        Some(v) => range.split("||").any(|alt| alt.split_whitespace().all(|term| match_one(v, term))),
    }
}

pub fn valid_range(range: &str) -> bool {
    range.split("||").all(|alt| alt.split_whitespace().all(|term| term == "*" || parse_term(term).is_some()))
}
