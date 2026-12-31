//! What a bucket should have and nobody said it has, a follower puts there itself: the leader may be
//! gone, and the object may not be asked for again for a year. And, with two regions, the follower
//! in the other one fills that region's bucket, a few seconds behind.
use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::time::Duration;

use futures::StreamExt;
use object_store::aws::{AmazonS3Builder, AwsCredential};
use object_store::path::Path;
use object_store::{Error, ObjectStore, ObjectStoreExt, ObjectStoreScheme, PutMode, PutOptions, UpdateVersion};

use crate::copy::{Bucket, copy};
use crate::login::Login;
use crate::relay::{Relay, now};

/// How long a bucket has to answer one request. One that is out of reach is asked again in a second.
const PATIENCE: Duration = Duration::from_secs(10);
/// Objects put there at once.
const AT_ONCE: usize = 64;
/// How many seconds the other region's bucket is behind: what is written to an object within them
/// goes there in one turn.
const BEHIND: u64 = 2;
/// After how many seconds here nobody can say any more what else a bucket was given meanwhile: this
/// follower was out of reach, or the bucket was.
const LATE: u64 = 120;

/// A region's bucket, as `RELAY_BUCKETS` names it.
pub struct Region {
    pub name: String,
    pub store: Box<dyn ObjectStore>,
    pub prefix: Path,
}

impl Region {
    /// `url`: s3://bucket/prefix, gs:// or az://, with the store's options after a `?`. What is not
    /// said there the environment says (AWS_ACCESS_KEY_ID and the like). The login may be in a file, which is read again when it changes (login.rs).
    pub fn open(name: &str, url: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut url = url::Url::parse(url)?;
        let mut options: Vec<(String, String)> = std::env::vars().map(|(k, v)| (k.to_lowercase(), v)).collect();
        options.extend(url.query_pairs().map(|(k, v)| (k.into_owned(), v.into_owned())));
        if options.iter().any(|(k, v)| k.contains("endpoint") && v.starts_with("http://")) {
            options.push(("allow_http".into(), "true".into()));
        }
        url.set_query(None);
        let file = options.iter().rev().find(|(k, v)| k == "aws_credentials_file" && !v.is_empty()).map(|(_, file)| file.clone());
        let (store, prefix) = match file.filter(|_| url.scheme() == "s3") {
            // (As the library does it, which takes a login only as a text.)
            Some(file) => {
                let said = |name: &str| options.iter().rev().find(|(k, v)| k == name && !v.is_empty()).map(|(_, v)| v.clone());
                let fixed = said("aws_access_key_id").zip(said("aws_secret_access_key")).map(|(key_id, secret_key)| AwsCredential { key_id, secret_key, token: said("aws_session_token") });
                let builder = options.into_iter().fold(AmazonS3Builder::new().with_url(url.as_str()), |builder, (k, v)| match k.parse() { Ok(k) => builder.with_config(k, v), Err(_) => builder });
                (Box::new(builder.with_credentials(Arc::new(Login::open(&file, fixed)?)).build()?) as Box<dyn ObjectStore>, Path::parse(ObjectStoreScheme::parse(&url)?.1)?)
            }
            None => object_store::parse_url_opts(&url, options)?,
        };
        Ok(Self { name: name.to_owned(), store, prefix })
    }

    fn at(&self, key: &str) -> Path {
        Path::from(format!("{}/v1/{key}", self.prefix))
    }
}

async fn soon<T>(asked: impl Future<Output = Result<T, Error>>) -> Result<T, Error> {
    let late = |e: tokio::time::error::Elapsed| Error::Generic { store: "bucket", source: Box::new(e) };
    tokio::time::timeout(PATIENCE, asked).await.map_err(late)?
}

impl Bucket for Region {
    type Error = Error;
    type Version = UpdateVersion;

    async fn get(&self, key: &str) -> Result<Option<(Vec<u8>, UpdateVersion)>, Error> {
        let at = self.at(key);
        match soon(async { let got = self.store.get(&at).await?; let version = UpdateVersion { e_tag: got.meta.e_tag.clone(), version: got.meta.version.clone() }; Ok((got.bytes().await?, version)) }).await {
            Ok((body, version)) => Ok(Some((body.to_vec(), version))),
            Err(Error::NotFound { .. }) => Ok(None),
            Err(e) => Err(e),
        }
    }

    async fn create(&self, key: &str, body: Vec<u8>) -> Result<(), Error> {
        match soon(self.store.put_opts(&self.at(key), body.into(), PutOptions::from(PutMode::Create))).await {
            Ok(_) | Err(Error::AlreadyExists { .. }) => Ok(()),
            Err(e) => Err(e),
        }
    }

    async fn swap(&self, key: &str, body: Vec<u8>, was: Option<UpdateVersion>) -> Result<bool, Error> {
        let mode = was.map_or(PutMode::Create, PutMode::Update);
        match soon(self.store.put_opts(&self.at(key), body.into(), PutOptions::from(mode))).await {
            Ok(_) => Ok(true),
            Err(Error::AlreadyExists { .. } | Error::Precondition { .. }) => Ok(false),
            Err(e) => Err(e),
        }
    }

    async fn list(&self, prefix: &str) -> Result<Vec<String>, Error> {
        let under = self.at(prefix);
        let root = format!("{}/v1/", self.prefix);
        let mut listed = self.store.list(Some(&under));
        let mut keys = Vec::new();
        while let Some(entry) = soon(async { listed.next().await.transpose() }).await? {
            keys.extend(entry.location.as_ref().strip_prefix(root.trim_start_matches('/')).map(str::to_owned));
        }
        Ok(keys)
    }

    async fn delete(&self, key: &str) -> Result<(), Error> {
        match soon(self.store.delete(&self.at(key))).await {
            Ok(()) | Err(Error::NotFound { .. }) => Ok(()),
            Err(e) => Err(e),
        }
    }
}

/// Once this is over no region's bucket lacks a file that another has, with all that workerd wrote down about it. (It was kept
/// through workerd's file interface, which writes into the bucket of the region it is in and into no other.)
pub async fn everywhere(buckets: &[Region], file: &str) -> Result<(), Error> {
    let asked = futures::future::join_all(buckets.iter().map(|b| async move { (b, soon(b.store.get(&b.at(file))).await) })).await;
    let (mut has, mut lacks) = (None, Vec::new());
    for (bucket, got) in asked {
        match got {
            Ok(got) => has = Some(got),
            Err(Error::NotFound { .. }) => lacks.push(bucket),
            Err(e) => return Err(e),
        }
    }
    if let Some(got) = has.filter(|_| !lacks.is_empty()) {
        let (attributes, body) = (got.attributes.clone(), soon(got.bytes()).await?);
        for bucket in lacks {
            let options = PutOptions { mode: PutMode::Create, attributes: attributes.clone(), ..PutOptions::default() };
            match soon(bucket.store.put_opts(&bucket.at(file), body.clone().into(), options)).await {
                Ok(_) | Err(Error::AlreadyExists { .. }) => {}
                Err(e) => return Err(e),
            }
        }
    }
    Ok(())
}

/// What a bucket has now: object, session, from which start up to where, and in how many more files.
pub type Placed = (String, u64, (u32, u32), usize);

/// Put in the bucket of region `r` what it should have had by now: `after` seconds after it came, or
/// soon, if that is this follower's `own` region and the cell is at home in the other; and at once
/// if the cell waits for it to start there.
pub async fn round(relay: &Relay, r: usize, region: &Region, own: Option<usize>, after: u64) -> (Vec<Placed>, Option<Error>) {
    let (home, unsettled) = relay.home();
    let after = match (home.region == r, unsettled) {
        (true, 1..) => 0,
        (false, _) if own == Some(r) => BEHIND,
        _ => after,
    };
    let (placed, wrong) = (RefCell::new(Vec::new()), Cell::new(None));
    let jobs = futures::stream::iter(relay.due(r, after));
    jobs.for_each_concurrent(AT_ONCE, |job| {
        let (placed, wrong) = (&placed, &wrong);
        async move {
            let late = job.since().is_some_and(|at| at + LATE <= now());
            let done = copy(region, &relay.who, &job, late, |part| relay.read(part), |to, files| {
                relay.placed((&job.object, job.session), r, (job.began, to), files);
                placed.borrow_mut().push((job.object.clone(), job.session, (job.began, to), files));
            });
            match done.await {
                Ok(swept) => {
                    relay.rings(&job, r);
                    if let Some(done) = swept {
                        relay.swept(&job, r, done);
                    }
                }
                Err(e) => wrong.set(Some(e)),
            }
        }
    }).await;
    (placed.into_inner(), wrong.into_inner())
}
