//! What is asked of a node itself, whoever listens for it: a program with a port (http.rs), or the one
//! it runs inside of (inside/).
//!
//!   PUT                 start it, or tell it again which nodes it can reach: { origin, app, scopes?, says?,
//!                       operator?, peers?, first?, authority?, plainHttp?, pages?, key? }. (Not `outside`: nobody
//!                       sets a key by asking for it.)
//!   GET                 what it is, what it runs, what is waiting
//!   POST link           { "up": false } cuts it off from the origin, { "up": false, "apart": true } from
//!                       every other node as well; true ends that, and catches up
//!   POST sync           catch up with the origin now
//!   POST leave          whoever used it has left
//!   GET  outbox         what was done while cut off, and what became of each
//!   POST mesh           turn to the nodes it can reach directly, now
//!   GET  carried        what it carries for other nodes (who for and how much: it cannot read it)
use crate::node::{Config, Node};
use crate::runtime::Response;
use appd_core::method::looks;
use appd_core::outside;
use serde_json::{json, Value};
use std::net::IpAddr;

/// What a node is to be, as it was said.
pub fn config(said: &Value) -> Result<Config, String> {
    let text = |key: &str| said[key].as_str().map(str::to_string);
    let (Some(origin), Some(app)) = (text("origin"), text("app")) else {
        return Err("a node is { \"origin\": \"https://...\", \"app\": \"...\" }, with \"scopes\": [...] if the operator enrols it, and \"says\": what it calls itself".into());
    };
    let scopes = said["scopes"].as_array().map(|s| s.iter().filter_map(|v| v.as_str().map(str::to_string)).collect());
    Ok(Config {
        pages: said["pages"] != json!(false), origin: origin.trim_end_matches('/').to_string(), app, scopes, says: text("says"), operator: text("operator"),
        peers: urls(said, "peers").unwrap_or_default(), first: urls(said, "first").unwrap_or_default(), authority: text("authority"), plain: said["plainHttp"] == json!(true), key: text("key"), alone: false, carried: None, caches: None, remembers: false,
        outside: outside::own(&said["outside"]).map_err(|why| format!("the systems outside that it asks by itself: {why}"))?,
    })
}
fn urls(said: &Value, key: &str) -> Option<Vec<String>> {
    said[key].as_array().map(|p| p.iter().filter_map(|v| v.as_str().map(|url| url.trim_end_matches('/').to_string())).collect())
}

/// What somebody who looks after a node asks of it.
pub fn control(node: &Node, method: &str, what: Option<&str>, said: &Value) -> Response {
    let after = |done: Result<(), String>| match done {
        Ok(()) => Response::json(200, &node.status()),
        Err(message) => Response::error(503, "OFFLINE", message),
    };
    match (method, what) {
        ("GET", None) => after(Ok(())),
        ("PUT", None) => {
            // Said again for a node that is already here: which nodes it can reach.
            if let Some(peers) = urls(said, "peers") {
                node.set_peers(peers);
            }
            if let Some(first) = urls(said, "first") {
                node.set_first(first);
            }
            // The first bundle is asked for at once; a node enrolled while the origin is out of reach
            // simply has nothing to run until it is not.
            let _ = node.sync();
            after(Ok(()))
        }
        ("GET", Some("outbox")) => Response::json(200, &node.outbox()),
        ("GET", Some("carried")) => Response::json(200, &node.carried()),
        ("POST", Some("link")) => {
            let up = said["up"] != json!(false);
            node.force(up, said["apart"] == json!(true));
            // Back in reach: what was done meanwhile is sent now, not at the next tick.
            if up {
                let _ = node.sync();
            }
            after(Ok(()))
        }
        ("POST", Some("leave")) => {
            node.leave();
            after(Ok(()))
        }
        ("POST", Some("sync")) => {
            node.put_nothing_off();
            after(node.sync())
        }
        ("POST", Some("mesh")) => match node.mesh() {
            Ok(report) => Response::json(200, &report),
            Err(message) => Response::error(503, "OFFLINE", message),
        },
        _ => Response::error(404, "NOT_FOUND", format!("no node operation {method} {}", what.unwrap_or(""))),
    }
}

/// What another node says to this one, signed (node.rs), or asks who it is.
pub fn mesh(node: &Node, method: &str, body: &[u8]) -> Response {
    if method == "POST" { node.receive(&serde_json::from_slice(body).unwrap_or(Value::Null)) } else { Response::json(200, &node.hello()) }
}

/// Is this host this same machine?
fn here(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost") || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}
/// The host of "host:port", or of "[::1]:port".
fn host(of: &str) -> Option<&str> {
    match of.strip_prefix('[') {
        Some(six) => six.split_once(']').map(|(host, _)| host),
        None => of.split(':').next(),
    }
}

/// What a page of another address is told that has a browser ask something here. A browser sends what any page
/// tells it to, to the machine it runs on as well, and what is asked at a node is asked on that device. So such
/// a page changes nothing here, and is told nothing when something changes. (What it has the browser look at, the
/// browser does not let it read.) After a node itself only whoever is at this machine looks, by this machine's
/// name: a page whose own name was made to lead here would pass for one of ours.
pub fn stranger(method: &str, path: &str, headers: &[(String, String)]) -> Option<Response> {
    let get = |name: &str| headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, said)| said.as_str());
    let to = get("host").unwrap_or_default();
    // The browser says so itself, except over plain HTTP to another machine. There it says which page sends
    // something, and that is held against where it was sent.
    let elsewhere = match (get("sec-fetch-site"), get("origin")) {
        (Some(from), _) => from != "same-origin" && from != "none",
        (None, Some(from)) => from.split_once("://").is_none_or(|(_, from)| !from.eq_ignore_ascii_case(to)),
        (None, None) => false,
    };
    let mut parts = path.split('/').filter(|part| !part.is_empty());
    let why = match parts.next() {
        // What nodes say to each other is signed, and anybody may ask whether somebody is there.
        Some("_mesh" | "_health") => return None,
        Some("_edge") if elsewhere || !host(to).is_some_and(here) => "a node is looked after on the machine it runs on, and by no page of another address",
        // Several people may use one device, and a page is one person's. It asks for theirs (`Node::changes`).
        Some("_edge") if parts.nth(2) == Some("outbox") && get("sec-fetch-site").is_some() => "what everybody did here is for whoever looks after the node: an app asks for its own person's, at /{app}/{scope}/_changes",
        Some("_edge") => return None,
        _ if elsewhere && (!looks(method) || path.ends_with("/_watch")) => "a page of another address changes nothing here, and is told of no change",
        _ => return None,
    };
    Some(Response::error(403, "NOT_FROM_HERE", why))
}

/// May a node talk to an origin at this address? HTTPS, or plain HTTP that does not leave this machine;
/// or any plain HTTP, where whoever starts the node says so in so many words (`plain`).
pub fn may(origin: &str, plain: bool) -> Result<(), String> {
    let odd = || format!("\"{origin}\" is not an address like https://host");
    let (scheme, rest) = origin.split_once("://").ok_or_else(odd)?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    // Nothing that one program may read as another host than the next does.
    if host.is_empty() || !host.chars().all(|c| c.is_ascii_alphanumeric() || "-._:[]".contains(c)) {
        return Err(odd());
    }
    let host = self::host(host).ok_or_else(odd)?;
    match scheme {
        "https" => Ok(()),
        "http" if plain || here(host) => Ok(()),
        "http" => Err(format!("{origin} is reached over plain HTTP: what people do and who they are would be read by anyone on the way. Use https, or say that plain HTTP is allowed, for development")),
        _ => Err(format!("\"{origin}\" is neither https nor http")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(method: &str, path: &str, headers: &[(&str, &str)]) -> Option<u16> {
        stranger(method, path, &headers.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect::<Vec<_>>()).map(|no| no.status)
    }

    #[test]
    fn a_page_of_another_address_does_not_look_after_a_node() {
        let asked = |headers: &[(&str, &str)]| told("GET", "/_edge/nodes/phone", headers);
        // Whoever is at the machine, with a program or a browser, and the pages the node itself hands out.
        for own in [&[("Host", "127.0.0.1:8790")][..], &[("host", "localhost:8790")], &[("host", "[::1]:8790")], &[("host", "LOCALHOST")], &[("host", "localhost:8790"), ("sec-fetch-site", "none")], &[("host", "localhost:8790"), ("origin", "http://localhost:8790"), ("sec-fetch-site", "same-origin")]] {
            assert_eq!(asked(own), None, "{own:?}");
        }
        for other in [
            // A page tells the browser to send it.
            &[("host", "127.0.0.1:8790"), ("origin", "https://elsewhere.example"), ("sec-fetch-site", "cross-site")][..],
            &[("host", "127.0.0.1:8790"), ("origin", "null")],
            &[("host", "127.0.0.1:8790"), ("sec-fetch-site", "cross-site")],
            // Another program's page on the same machine.
            &[("host", "127.0.0.1:8790"), ("origin", "http://127.0.0.1:3000"), ("sec-fetch-site", "same-site")],
            &[("host", "127.0.0.1:8790"), ("origin", "http://localhost:8790")],
            // Its own name leads here.
            &[("host", "elsewhere.example:8790"), ("origin", "http://elsewhere.example:8790"), ("sec-fetch-site", "same-origin")],
            &[("host", "127.0.0.1.elsewhere.example:8790")],
            &[("host", "localhost.elsewhere.example")],
            &[("host", "")],
            &[],
        ] {
            assert_eq!(asked(other), Some(403), "{other:?}");
        }
    }

    #[test]
    fn what_everybody_did_on_a_device_is_handed_to_a_program_there_and_to_no_page() {
        let asked = |path: &str, site: &[(&str, &str)]| told("GET", path, &[&[("host", "127.0.0.1:8790")], site].concat());
        for (path, page) in [("/_edge/nodes/phone/outbox", Some(403)), ("//_edge/nodes//phone/outbox/", Some(403)), ("/_edge/nodes/phone", None), ("/_edge/nodes/outbox", None)] {
            assert_eq!([asked(path, &[]), asked(path, &[("sec-fetch-site", "same-origin")]), asked(path, &[("sec-fetch-site", "none")])], [None, page, page], "{path}");
        }
    }

    #[test]
    fn a_page_of_another_address_changes_nothing_at_a_node_and_is_told_of_no_change() {
        let own = [
            &[("host", "127.0.0.1:8790")][..],
            // The pages it hands out, by whatever name they were opened.
            &[("host", "store.example"), ("origin", "http://store.example")],
            &[("host", "Store.example:8790"), ("origin", "http://store.example:8790")],
            &[("host", "localhost:8790"), ("sec-fetch-site", "none")],
            // What stands in front of it may write another name there. Then the browser's own word stands.
            &[("host", "10.0.0.7:8790"), ("origin", "https://store.example"), ("sec-fetch-site", "same-origin")],
        ];
        let others = [
            &[("host", "127.0.0.1:8790"), ("origin", "https://elsewhere.example"), ("sec-fetch-site", "cross-site")][..],
            &[("host", "127.0.0.1:8790"), ("origin", "https://elsewhere.example")],
            &[("host", "127.0.0.1:8790"), ("origin", "null")],
            &[("host", "127.0.0.1:8790"), ("origin", "http://127.0.0.1:3000"), ("sec-fetch-site", "same-site")],
            &[("host", "store.example"), ("origin", "http://store.example.elsewhere.example")],
            &[("host", "store.example"), ("sec-fetch-site", "cross-site")],
        ];
        for path in ["/shop/main/orders", "/@box/shop/main/orders"] {
            let watch = format!("{path}/_watch");
            for headers in own {
                for method in ["GET", "POST", "PUT", "DELETE"] {
                    assert_eq!(told(method, path, headers), None, "{method} {headers:?}");
                }
                assert_eq!(told("GET", &watch, headers), None, "{headers:?}");
            }
            for headers in others {
                for method in ["POST", "PUT", "PATCH", "DELETE", "OPTIONS", "get"] {
                    assert_eq!(told(method, path, headers), Some(403), "{method} {headers:?}");
                }
                assert_eq!(told("GET", &watch, headers), Some(403), "{headers:?}");
                // A link leads here from anywhere.
                assert_eq!(told("GET", path, headers), None, "{headers:?}");
            }
        }
        // What another node says is signed.
        for path in ["/_mesh/box", "/_health"] {
            assert_eq!(told("POST", path, others[0]), None, "{path}");
        }
    }

    #[test]
    fn a_browser_is_told_with_every_answer_what_there_is_to_run_in_it() {
        let policy = |response: Response| response.shown().headers.into_iter().filter(|(name, _)| name == "content-security-policy").map(|(_, value)| value).collect::<Vec<_>>();
        for answer in [Response::json(200, &json!({})), Response::error(404, "NONE", "none"), Response { status: 200, content_type: "text/html".into(), body: b"<script>x</script>".to_vec(), headers: Vec::new() }] {
            assert!(matches!(&policy(answer)[..], [one] if one.starts_with("sandbox;")));
        }
        // What says so itself stands, and is said once: the files of a web app, and what else has its own.
        let web = "frame-ancestors 'self'";
        for page in [Response::json(200, &json!({})).with("content-security-policy", web), Response::json(200, &json!({})).with("content-security-policy", web).with("x-content-type-options", "nosniff")] {
            let page = page.shown();
            assert!(page.headers.len() == 4 && page.headers.contains(&("x-content-type-options".into(), "nosniff".into())), "{:?}", page.headers);
            assert_eq!(policy(page), [web]);
        }
    }

    #[test]
    fn a_browser_is_told_to_keep_nothing_but_what_a_component_says_it_may() {
        let by = |response: Response| response.shown().headers.into_iter().filter(|(name, _)| name == "cache-control").map(|(_, value)| value).collect::<Vec<_>>();
        assert_eq!(by(Response::json(200, &json!({}))), ["no-store"]);
        assert_eq!(by(Response::json(200, &json!({})).with("cache-control", "public, max-age=60")), ["public, max-age=60"]);
    }

    #[test]
    fn data_says_that_there_may_be_a_page_at_the_same_address_and_nothing_else_does() {
        let by = |response: Response| response.shown().headers.into_iter().filter(|(name, _)| name == "vary").map(|(_, value)| value).collect::<Vec<_>>();
        let of = |kind: &str| Response { status: 200, content_type: kind.into(), body: b"x".to_vec(), headers: Vec::new() };
        assert_eq!(by(Response::json(200, &json!({}))), ["accept"]);
        assert_eq!(by(Response::error(404, "NONE", "none")), ["accept"]);
        // What it says of that itself stands beside it.
        assert_eq!(by(Response::json(200, &json!({})).with("vary", "accept-encoding")), ["accept-encoding", "accept"]);
        for kind in ["image/png", "text/html; charset=utf-8", "application/pdf"] {
            assert!(by(of(kind)).is_empty(), "{kind}");
        }
        // A web app's file, which a page finds again by its address alone; and data that was handed on, and says it already.
        assert!(by(of("application/json").with("content-security-policy", "object-src 'none'")).is_empty());
        assert_eq!(by(Response::json(200, &json!({})).shown()), ["accept"]);
    }

    #[test]
    fn plain_http_goes_no_further_than_this_machine() {
        for origin in ["https://shop.example.com", "https://10.0.0.7:8443", "http://127.0.0.1:8787", "http://localhost:8787", "http://[::1]:8787", "http://127.8.8.8", "http://LOCALHOST/x"] {
            assert_eq!(may(origin, false), Ok(()), "{origin}");
        }
        for origin in ["http://shop.example.com", "http://10.0.0.7:8787", "http://localhost.example.com", "http://127.0.0.1.example.com", "http://[2001:db8::1]:80"] {
            assert!(may(origin, false).unwrap_err().contains("plain HTTP"), "{origin}");
            assert_eq!(may(origin, true), Ok(()), "{origin}");
        }
        for origin in ["ftp://127.0.0.1", "127.0.0.1:8787", "", "/x", "http://", "http://localhost@shop.example.com", "http://localhost\\.example.com", "http://[::1", "http:// localhost"] {
            assert!(may(origin, true).is_err(), "{origin}");
        }
    }
}
