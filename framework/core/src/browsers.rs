//! What a browser does with what it is answered (ADR 94).
//!
//! A component reaches nothing but its host. A page it answers with would be code at the application's own
//! address all the same, in the browser of whoever is signed in there, if that browser ran it. So with every
//! answer a browser is told that there is nothing in it to run. Only the files of a web app, which a team
//! releases as such, say otherwise. And what a browser sends by itself counts for nothing: whose request it
//! is is said in a header, which no page of another address can have a browser send (`data::token_of`).

/// An answer of appd's. Something else may stand where the origin should be, and answers too: a page to sign in at, a
/// proxy, a balancer with nobody behind it. A node takes nothing that does not say this for an answer to what it asked
/// (`Node::its` in `framework/edge/src/node.rs`), nor does the worker that has a page ready with no connection.
pub const OURS: (&str, &str) = ("x-appd", "1");
/// With every answer that says nothing of it itself. Whoever opens its address sees a document from nowhere:
/// no script, no form, nothing from elsewhere. And it is taken for what it says it is, and for nothing else.
///
/// `vary` goes with data (JSON) only, and is added to what an answer says of that itself. Where a component answers with
/// data a browser may be given a page (`data::Routed::Page`): which of the two depends on what was asked for. A browser that
/// is not told so keeps the data under the address, and shows that to whoever comes back to the page. Pictures and files
/// are nobody's page, and what says itself what may be run in it is a web app's file.
///
/// And it is kept nowhere, unless a component says for how long it may be (`cache`). A browser that is told nothing writes
/// what somebody was shown on its disk, where it still is after they have left.
pub const SHOWN: [(&str, &str); 5] = [
    OURS,
    ("content-security-policy", "sandbox; default-src 'none'; img-src 'self' data:; style-src 'unsafe-inline'; frame-ancestors 'self'"),
    ("x-content-type-options", "nosniff"),
    ("vary", "accept"),
    ("cache-control", "no-store"),
];
/// With the files of a web app. What its scripts may do its team says in the page itself, if it wants them held
/// to something. That no page of another address shows it inside itself is said here, for every web app.
pub const WEB: [(&str, &str); 3] = [
    ("content-security-policy", "object-src 'none'; base-uri 'self'; frame-ancestors 'self'"),
    ("referrer-policy", "same-origin"),
    ("x-content-type-options", "nosniff"),
];
/// Of an answer a node had from somebody else it hands on what begins with "x-", and these.
pub const HANDED_ON: [&str; 6] = ["cache-control", "content-security-policy", "idempotency-replayed", "referrer-policy", "retry-after", "vary"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_that_only_components_say_is_run_and_a_web_app_is_shown_in_no_other_page() {
        let policy = |all: &[(&str, &str)]| all.iter().find(|(name, _)| *name == "content-security-policy").unwrap().1.split("; ").map(str::to_string).collect::<Vec<_>>();
        let (shown, web) = (policy(&SHOWN), policy(&WEB));
        // Nothing is allowed to a sandbox but what is named beside the word.
        assert!(shown.contains(&"sandbox".to_string()) && shown.contains(&"default-src 'none'".to_string()) && !shown.iter().any(|one| one.starts_with("script-src")), "{shown:?}");
        assert!(!web.iter().any(|one| one.starts_with("sandbox")), "{web:?}");
        for all in [shown, web] {
            assert!(all.contains(&"frame-ancestors 'self'".to_string()), "{all:?}");
        }
        // A node that handed on the page and not its rules would have it taken for a component's. One that kept to itself
        // that an address has a page and data would have a browser take one for the other.
        for (name, _) in WEB.into_iter().chain(SHOWN) {
            assert!(name.starts_with("x-") || HANDED_ON.contains(&name), "{name}");
        }
    }
}
