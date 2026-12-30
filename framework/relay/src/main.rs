//!   RELAY_DIR=/state RELAY_KEY=<secret> RELAY_BUCKETS="here=s3://cell/appd" appd-relay
//!
//! RELAY_LISTEN (0.0.0.0:7100) is where it answers. RELAY_BUCKETS is each region's name and bucket,
//! one or two, in the same order at every follower. A bucket is what WORKERD_CLUSTER_BUCKET is to the
//! workerds it follows (s3://, gs:// or az://), with options after a `?` (endpoint=...), or the
//! cloud's own variables for them. With two regions: RELAY_REGION, the one this follower is in, if
//! it is in one of them, and RELAY_PEERS, the other followers' URLs.
//!
//!   appd-relay home     where the cell is at home (home.rs). RELAY_FOLLOWERS, each as <who>@<url>,
//!                      RELAY_REGION, where this is asked, and RELAY_PREFERS, where it should be
//!   appd-relay gone <host:port> <bucket>
//!                      whoever ran at that address has died: its peers need not wait for its lease (gone.rs). Asked by
//!                      whoever saw it end; refused as long as somebody answers there
//!   appd-relay last <host:port> <bucket>
//!                      whoever runs at that address leaves: this ends well once it has signed out, if it was the only one, and
//!                      fails at once if somebody else is signed in (gone.rs)
//!   appd-relay key <host:port> <bucket> [<file>]
//!                      whether one may start at that address with this WORKERD_CLUSTER_KEY, and with this file of systems outside (key.rs).
//!                      If not it ends with 3, and says why. The file may be missing, and nobody starts with one that is not in order
//!                      (outside.rs)
//!   appd-relay room <host:port> <bucket> <MB> <MB at first> <seconds>
//!                      whether whoever runs at that address, holds that much, held that much right after its start and has run for so
//!                      long is to leave now, because the machine is short of memory (room.rs). This ends well for one at a time
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use appd_relay::gone::{Left, gone, who_is_left};
use appd_relay::home::{Cell, Where};
use appd_relay::http::{Follower, serve, signature};
use appd_relay::key::{Alike, May, may_start};
use appd_relay::outside;
use appd_relay::relay::Relay;
use appd_relay::room::{Process, may_leave, would_help};
use appd_relay::upload::{self, Placed, Region};

type Any = Box<dyn std::error::Error>;

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}
fn need(name: &str) -> Result<String, String> {
    var(name).ok_or_else(|| format!("set {name}"))
}
fn key() -> Result<Vec<u8>, Any> {
    let key = need("RELAY_KEY")?.into_bytes();
    if key.len() < 32 { Err("RELAY_KEY has to be 32 bytes at least".into()) } else { Ok(key) }
}

#[tokio::main]
async fn main() {
    let ran = match std::env::args().nth(1).as_deref() {
        None => run().await,
        Some("home") => home().await,
        Some("gone") => sign_out().await,
        Some("last") => last().await,
        Some("key") => same_key().await,
        Some("room") => room().await,
        Some(other) => Err(format!("appd-relay, or appd-relay home, gone, last, key or room; not {other}").into()),
    };
    if let Err(e) = ran {
        eprintln!("[relay] {e}");
        std::process::exit(1);
    }
}

async fn home() -> Result<(), Any> {
    let named = |f: &str| f.split_once('@').map(|(who, url)| (who.to_owned(), url.to_owned())).ok_or("RELAY_FOLLOWERS: each as <who>@<url>");
    let cell = Cell { followers: need("RELAY_FOLLOWERS")?.split_whitespace().map(named).collect::<Result<_, _>>()?, key: key()?, region: need("RELAY_REGION")?, prefers: need("RELAY_PREFERS")? };
    match cell.look().await? {
        Where::Here { term, ready } => println!("here {term} {}", if ready { "ready" } else { "settling" }),
        Where::There(region) => println!("there {region}"),
        Where::Unknown | Where::Claim(_) => println!("unknown"),
    }
    Ok(())
}

/// How long whoever waits to start another in its place is kept waiting for this. Its lease ends without it, too.
const SOON: Duration = Duration::from_secs(3);

/// Which process is meant, and the bucket it is signed in at.
fn meant() -> Result<(String, Region), Any> {
    let (Some(address), Some(bucket)) = (std::env::args().nth(2), std::env::args().nth(3)) else { return Err("appd-relay gone, last, key or room <host:port> <bucket>".into()) };
    Ok((address, Region::open("here", &bucket)?))
}

async fn sign_out() -> Result<(), Any> {
    let (address, bucket) = meant()?;
    let asked = async {
        // "Nobody listens here" is the machine's own word for it. Silence may be a line that is cut.
        match tokio::net::TcpStream::connect(&address).await {
            Err(e) if e.kind() == ErrorKind::ConnectionRefused => Ok(gone(&bucket, &address).await?),
            Err(e) => Err(Any::from(format!("whether anybody runs at {address} is not known: {e}"))),
            Ok(_) => Err(Any::from(format!("somebody runs at {address}"))),
        }
    };
    let out = tokio::time::timeout(SOON, asked).await.map_err(|_| format!("the bucket did not answer: who was at {address} is waited for until its lease is over"))??;
    for node in out {
        println!("[relay] {node} was at {address} and is signed out");
    }
    Ok(())
}

/// How long workerd may take to hand over what it has (its own `stopTimeoutMs`). After that it has ended anyway.
const LEAVES: Duration = Duration::from_secs(8);

async fn last() -> Result<(), Any> {
    let (address, bucket) = meant()?;
    let waited = async {
        loop {
            match who_is_left(&bucket, &address, now()?).await? {
                Left::Nobody => return Ok(()),
                Left::Another => return Err(Any::from("somebody else is signed in")),
                Left::Itself => tokio::time::sleep(Duration::from_millis(50)).await,
            }
        }
    };
    tokio::time::timeout(LEAVES, waited).await.map_err(|_| format!("whoever runs at {address} has not signed out"))?
}

fn now() -> Result<u64, Any> {
    Ok(SystemTime::UNIX_EPOCH.elapsed()?.as_millis() as u64)
}

/// What this ends with where one may not start: anything else that goes wrong here is no reason to keep it from it.
const NOT: i32 = 3;

async fn same_key() -> Result<(), Any> {
    let (address, bucket) = meant()?;
    let key = need("WORKERD_CLUSTER_KEY")?;
    let not = |why: String| -> ! {
        println!("{why}");
        std::process::exit(NOT)
    };
    let asks = std::env::args().nth(4).and_then(|file| outside::read(&file).unwrap_or_else(|why| not(format!("not started: {why}"))));
    let asked = tokio::time::timeout(SOON, may_start(&bucket, &address, key.as_bytes(), asks.as_deref(), now()?)).await;
    let what = |other| match other { Alike::Key => "another WORKERD_CLUSTER_KEY", Alike::Outside => "another outside.json, or one of the two has none" };
    not(match asked.map_err(|_| "the bucket did not answer: whether the others have the same WORKERD_CLUSTER_KEY is not known")?? {
        May::Start => return Ok(()),
        May::NotYet(other) => format!("one started a moment ago that has {}. All in one place need the same", what(other)),
        May::NotBeside(other, others) => format!("not started: whoever runs at {} has {}. Give this one the same, or stop all the others first to change it", others.join(", "), what(other)),
    })
}

async fn room() -> Result<(), Any> {
    let (address, bucket) = meant()?;
    let mut said = std::env::args().skip(4).map(|n| n.parse::<u64>());
    let (Some(Ok(holds)), Some(Ok(began_with)), Some(Ok(ran))) = (said.next(), said.next(), said.next()) else { return Err("appd-relay room <host:port> <bucket> <MB> <MB at first> <seconds>".into()) };
    if !would_help(&std::fs::read_to_string("/proc/meminfo")?, &Process { holds, began_with, ran }) {
        return Err("it stays".into());
    }
    let may = tokio::time::timeout(SOON, may_leave(&bucket, &address, now()?)).await.map_err(|_| "the bucket did not answer: whether another one leaves is not known")??;
    if may { Ok(()) } else { Err("another one left or started a moment ago".into()) }
}

async fn run() -> Result<(), Any> {
    let key = key()?;
    let open = |named: &str| named.split_once('=').ok_or_else(|| "RELAY_BUCKETS: each as <region>=<url>".into()).and_then(|(name, url)| Region::open(name, url));
    let named = need("RELAY_BUCKETS")?;
    let buckets = || named.split_whitespace().map(open).collect::<Result<Vec<Region>, Any>>();
    // (Once for whoever asks, and once for what fills them.)
    let (regions, filled) = (buckets()?, buckets()?);
    if !(1..=2).contains(&regions.len()) {
        return Err("RELAY_BUCKETS: one region or two".into());
    }
    let own = var("RELAY_REGION").and_then(|region| regions.iter().position(|r| r.name == region));
    let peers: Vec<String> = var("RELAY_PEERS").map(|p| p.split_whitespace().map(str::to_owned).collect()).unwrap_or_default();
    let relay = Arc::new(Relay::open(&PathBuf::from(need("RELAY_DIR")?), regions.len())?.within(own));
    let listener = tokio::net::TcpListener::bind(var("RELAY_LISTEN").unwrap_or_else(|| "0.0.0.0:7100".into())).await?;
    eprintln!("[relay] {} listens on {}, with {} parts from before", relay.who, listener.local_addr()?, relay.holds().0);

    // A bucket that is out of reach keeps nobody waiting but its own thread.
    for (r, region) in filled.into_iter().enumerate() {
        let (relay, peers, key) = (Arc::clone(&relay), peers.clone(), key.clone());
        std::thread::Builder::new().name(format!("bucket {}", region.name)).spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("a runtime");
            runtime.block_on(fill(&relay, r, &region, own, &peers, &key));
        })?;
    }
    let tidying = Arc::clone(&relay);
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            if let Err(e) = tidying.tidy().await {
                eprintln!("[relay] tidying up: {e}");
            }
        }
    });
    let follower = Arc::new(Follower { relay, key, regions });
    let mut stop = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    tokio::select! {
        served = serve(listener, follower) => served?,
        _ = stop.recv() => {}
        _ = tokio::signal::ctrl_c() => {}
    }
    Ok(())
}

/// How many seconds a follower waits to be told that a bucket has something before it puts it there itself.
const AFTER: u64 = 30;

/// Put in a region's bucket what it lacks, for ever, and say so to the other followers.
async fn fill(relay: &Relay, r: usize, region: &Region, own: Option<usize>, peers: &[String], key: &[u8]) {
    let http = reqwest::Client::builder().timeout(Duration::from_secs(5)).build().expect("an HTTP client");
    let mut said = String::new();
    loop {
        tokio::time::sleep(Duration::from_millis(250)).await;
        let (placed, wrong) = upload::round(relay, r, region, own, AFTER).await;
        if !placed.is_empty() {
            let body = placed.iter().map(|(object, session, (began, to), files): &Placed| format!("{object} {session} {to} {files} {began}\n")).collect::<String>();
            let target = format!("/v1/placed?region={}", region.name);
            let signed = signature(key, "POST", &target, body.as_bytes());
            // One that does not hear it puts them there itself, where they are.
            let tell = peers.iter().map(|url| http.post(format!("{url}{target}")).header("authorization", &signed).body(body.clone()).send());
            futures::future::join_all(tell).await;
        }
        let wrong = wrong.map_or_else(String::new, |e| e.to_string());
        if wrong != said && !wrong.is_empty() {
            eprintln!("[relay] the bucket in {}: {wrong}", region.name);
        }
        if !wrong.is_empty() {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        said = wrong;
    }
}
