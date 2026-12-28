//! `appd-edge`: an edge host as a program, for a node the operator enrolled (and for tests, where one
//! process stands in for any number of buildings and devices).
//!
//!   appd-edge serve [--port 8788] [--data <dir>]
//!
//! It answers this machine only. Its nodes are started over HTTP: PUT /_edge/nodes/{node} (front.rs).
use appd_edge::http::Edge;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    if args.first().map(String::as_str) != Some("serve") {
        eprintln!("usage: appd-edge serve [--port 8788] [--data <dir>]");
        std::process::exit(2);
    }
    // A device that is served from here is somebody's phone only as far as a scenario goes.
    appd_edge::machine::stand_in_for_phones();
    let port = flag("--port").unwrap_or_else(|| "8788".into());
    let edge = Edge::new(flag("--data"), None);
    let listening = match edge.listen(&format!("127.0.0.1:{port}")) {
        Ok(port) => port,
        Err(message) => {
            eprintln!("appd-edge: {message}");
            std::process::exit(1);
        }
    };
    eprintln!("[appd-edge] listening on http://127.0.0.1:{listening}");
    loop {
        std::thread::park();
    }
}
