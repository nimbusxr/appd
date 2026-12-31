//! What a node keeps: one SQLite database.
//!
//!   meta       the node's own facts: where the origin is, its key, the bundle it runs
//!   artifacts  the components embedded on it, by digest
//!   entities   the stored things it holds a copy of, and `state`, what each holds
//!   base_entities, base_state   those copies as the origin last gave them, so a guess can be dropped
//!   guessed    which of them were written here since
//!   lent       which of them somebody's device showed, and the origin did not give
//!   unsent     the changes that are in a copy, and that the origin had not heard of when it was made; `base_unsent`, those that were in it
//!              when it came
//!   outbox     the requests people made while the origin could not be reached
//!   grants     the origin's signed word on who a session is
//!   sessions   the session last used in each scope, to ask the origin with
//!   reads      what was read lately, so the copy covers it
//!   docs       the records settled by merge: who wrote what (see framework/core/src/merge.rs)
//!   numbers    the blocks of numbers the origin gave this node to hand out
//!   passed_on  the changes passed on to the origin that it has not answered, and what each was
//!              to be given
//!   times      how long answers took, until the origin has been told
//!   carried    requests other nodes made, kept sealed until the origin can be given them
//!   vouched    copies the origin signed of what is this device's person's own
//!   offers     what this device's person showed of themselves, what for, and what came of it
//!   shown      what other people's devices showed this node, and what was done on the strength of it
//!   asked      what systems outside were asked from here, by the name each question has, and what they said
//!   begun      the changes that asked one, from when they first did until they are over; or what one came to that came to nothing
use appd_core::after::Owed;
use appd_core::merge::{self, Doc};
use appd_core::once::Promised;
use appd_core::outside::AskedOutside;
use appd_core::present::Vouched;
use appd_core::replay::Touched;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// The database, and what is being stored as one, if something is (`Db::whole`).
pub struct Db(pub Connection, RefCell<Together>);

/// Things that are stored all together or not at all.
#[derive(Default)]
enum Together {
    #[default]
    None,
    Whole,
    /// One of them could not be written, and why. So nor are the others.
    Broken(String),
}
/// See `Db::whole`.
pub struct Whole<'a>(Option<rusqlite::Transaction<'a>>, &'a Db);
impl Whole<'_> {
    /// Store it. An error: something of it could not be written, or it could not be stored, and nothing
    /// of it is.
    pub fn commit(mut self) -> Result<(), String> {
        let all = self.0.take().expect("it is stored once");
        match self.1.1.take() {
            Together::Broken(why) => Err(why),
            _ => all.commit().map_err(|e| e.to_string()),
        }
    }
    /// Store nothing of it.
    pub fn rollback(mut self) -> Result<(), String> {
        self.0.take().expect("it is stored once").finish().map_err(|e| e.to_string())
    }
}
impl Drop for Whole<'_> {
    /// Not committed: nothing of it was written.
    fn drop(&mut self) {
        self.1.1.take();
    }
}

/// Changes that are in a record already: the node that carried them out -> the name of each, and when that was.
pub type Unsent = BTreeMap<String, BTreeMap<String, u64>>;

/// How long it is kept what an unanswered change was to be given: as long as its sender may
/// still ask for it.
const PASSED_MS: u64 = 24 * 3_600_000;
/// How long it is known what a system outside was asked from here, and what it said: longer than anybody may ask for it again.
const ASKED_MS: u64 = 48 * 3_600_000;
/// How long it is remembered what became of a request that was kept here.
const OVER_MS: u64 = 30 * 24 * 3_600_000;
/// How often a request is sent, and nobody says what became of it, until nothing waits for it any more: something on the way
/// does not let it through, say. It is still sent again, for as long as it takes. (Where what does it at the origin breaks
/// down over it, that is a claim there by then: framework/core/src/replay.rs.)
pub const TRIES: u32 = 8;
/// How many requests a node carries for any one other, how large each may be, and how many and how much
/// of it there may be in all.
const CARRIED: u64 = 200;
pub(crate) const CARRIED_BYTES: usize = 256 * 1024;
const CARRIED_IN_ALL: u64 = 1_000;
const CARRIED_BYTES_IN_ALL: usize = 32 * 1024 * 1024;
/// How much of it is said at once, to the origin or to another node: some of it gets there also where
/// little does, and it is far less than anybody takes in (framework/core/src/carries.rs).
const AT_ONCE_BYTES: usize = 2 * 1024 * 1024;
/// What is handed over, in parts of as much as is said at once.
pub(crate) fn at_once(all: &[Value]) -> Vec<&[Value]> {
    let long = |one: &Value| one["sealed"].as_str().map_or(0, str::len);
    let mut size = all.first().map_or(0, long);
    let mut fits = |next: &Value| {
        size += long(next);
        let fits = size <= AT_ONCE_BYTES;
        if !fits {
            size = long(next);
        }
        fits
    };
    all.chunk_by(|_, next| fits(next)).collect()
}

/// A request someone made while the node could not reach the origin.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Queued {
    pub seq: i64,
    pub id: String,
    /// The key it was sent with (`idempotency-key`), by which its sender knows it again, also after the app was closed.
    pub key: Option<String>,
    pub made_at: u64,
    pub subject: Option<String>,
    pub scope: String,
    pub method: String,
    /// The path within the scope, with its query.
    pub path: String,
    /// The session it was made under (authorization, x-subject), and what its body is (content-type).
    pub headers: Value,
    pub body: String,
    /// "run": the node ran it and showed its guess. "queue": kept without being run. "with": another
    /// node, which this one asks first, did it and sends it on; kept here too, should it not.
    pub mode: String,
    /// "pending", then "applied", "refused", "held" or "settled".
    pub state: String,
    pub status: Option<u16>,
    pub answer: Option<String>,
    /// How often it was sent, and nobody said what became of it nor that it is known in a moment.
    pub attempts: u32,
    /// What the components were given when the node ran it, as JSON (`Inputs` in runtime.rs): run again
    /// with that, it makes the same things.
    pub inputs: String,
    /// What somebody's own node showed for it, as it is sent on (present.rs); empty for most.
    pub presented: String,
    /// What it touched here: which of the others it has to come after at the origin. None:
    /// that is not known.
    pub touched: Option<Touched>,
    /// The node that asked for it through this one, and what the origin is sent to show that
    /// (first.rs). None: it was asked here.
    pub via: Option<Value>,
    /// What this node added to the counters of records settled by merge when it ran it. Should
    /// another node's count of the same request be the one that stands, this is what is taken back.
    pub counted: Counts,
}
/// A record -> a counter of it -> how much was added, less what was taken away.
pub type Counts = BTreeMap<String, BTreeMap<String, f64>>;

/// Something this device's person showed of themselves.
#[derive(Clone, Debug)]
pub struct Offer {
    pub id: String,
    pub subject: String,
    /// The request it is for, as JSON (`appd_core::present::Purpose`).
    pub purpose: Value,
    pub made: u64,
    pub expires: u64,
    /// What whoever it was shown to gave back, checked.
    pub slip: Option<Value>,
}

/// Something another person's device showed this node.
#[derive(Clone, Debug)]
pub struct Seen {
    pub id: String,
    /// The key of the device that showed it.
    pub device: String,
    /// The presentation, as it is sent on.
    pub text: String,
    pub at: u64,
    /// The request it was used for; a consent is good for one.
    pub request: Option<String>,
    /// What this node gave the person for it: a code for their device to read.
    pub slip: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Grant {
    pub scope: String,
    /// sha-256 of the session token it is for.
    pub token: String,
    pub subject: Option<String>,
    pub closed: bool,
    pub expires: u64,
    /// The origin's signed envelope, as it came.
    pub envelope: String,
    /// The headers that carry the session, to use it again.
    pub headers: Value,
    /// The origin's word on who it is for others to read: what this device can show.
    pub pass: Option<Vouched>,
}
impl Grant {
    /// The conditions that held for them when the origin was last asked, by key: its word too, and
    /// good for as long as the rest of it.
    pub fn holds(&self, time: u64) -> Vec<String> {
        if self.expires <= time {
            return Vec::new();
        }
        let envelope: Value = serde_json::from_str(&self.envelope).unwrap_or(Value::Null);
        let said: Value = envelope["payload"].as_str().and_then(|payload| serde_json::from_str(payload).ok()).unwrap_or(Value::Null);
        serde_json::from_value(said["holds"].clone()).unwrap_or_default()
    }
}

/// The database as a node's threads share it. Whoever has it may take it again, so that a
/// request run here can have it from its first write to its last (`Db::whole`), and what others
/// write meanwhile is not taken back with it.
pub type Shared = std::sync::Arc<crate::os::Held<Db>>;

/// Make a file that only whoever runs this program can read, or make one that is there so.
#[cfg(not(target_arch = "wasm32"))]
pub fn private(path: &std::path::Path) -> std::io::Result<()> {
    let mut open = std::fs::OpenOptions::new();
    open.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        open.mode(0o600).open(path)?.set_permissions(std::fs::Permissions::from_mode(0o600))
    }
    #[cfg(not(unix))]
    open.open(path).map(|_| ())
}

/// What puts records back to what the origin last gave of them. `which`: their names, in SQL, with a list of names (JSON) as `?1`.
fn back(which: &str) -> [String; 8] {
    [
        format!("DELETE FROM entities WHERE name IN ({which})"),
        format!("DELETE FROM state WHERE entity IN ({which})"),
        format!("DELETE FROM unsent WHERE name IN ({which}) AND name NOT IN (SELECT entity FROM docs)"),
        format!("INSERT INTO entities (name, schema) SELECT name, schema FROM base_entities WHERE name IN ({which})"),
        format!("INSERT INTO state (entity, key, value) SELECT entity, key, value FROM base_state WHERE entity IN ({which})"),
        format!("INSERT OR IGNORE INTO unsent (name, id, by, at) SELECT name, id, by, at FROM base_unsent WHERE name IN ({which})"),
        format!("DELETE FROM lent WHERE name IN ({which})"),
        format!("DELETE FROM guessed WHERE name IN ({which})"),
    ]
}

impl Db {
    /// What is written from here until it is committed is stored whole or not at all. Dropped
    /// without that, cut off by a power cut, or with something in it that could not be written, none
    /// of it was.
    pub fn whole(&self) -> Result<Whole<'_>, String> {
        let all = self.0.unchecked_transaction().map_err(|e| e.to_string())?;
        self.1.replace(Together::Whole);
        Ok(Whole(Some(all), self))
    }
    /// Write something. An error (the disk is full, say): it is not written, and nor is anything else
    /// of the whole it belongs to, whatever is made of this. SQLite may have given that up already, and
    /// would store what comes after it by itself.
    pub(crate) fn write(&self, sql: &str, with: impl rusqlite::Params) -> Result<usize, String> {
        self.written(|| self.0.execute(sql, with))
    }
    fn write_all(&self, sql: &str) -> Result<(), String> {
        self.written(|| self.0.execute_batch(sql))
    }
    fn written<T>(&self, write: impl FnOnce() -> rusqlite::Result<T>) -> Result<T, String> {
        if let Together::Broken(why) = &*self.1.borrow() {
            return Err(why.clone());
        }
        write().map_err(|e| {
            let why = e.to_string();
            crate::os::say(&format!("[appd-edge] this could not be kept: {why}"));
            if !matches!(&*self.1.borrow(), Together::None) {
                self.1.replace(Together::Broken(why.clone()));
            }
            why
        })
    }
    /// What is written from here until `as_before` is only tried, within whatever goes on.
    pub fn aside(&self) -> Result<(), String> {
        self.write_all("SAVEPOINT aside")
    }
    pub fn as_before(&self) -> Result<(), String> {
        self.write_all("ROLLBACK TO aside; RELEASE aside")
    }
    pub fn open(path: Option<&str>) -> rusqlite::Result<Db> {
        let db = match path {
            Some(path) => crate::os::database(path)?,
            None => Connection::open_in_memory()?,
        };
        // (What is deleted here is overwritten, always: a record that goes had earlier versions, and what is left of
        // those where nothing is any more would otherwise stay. It takes a thirtieth more of the time of a write.)
        db.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA secure_delete = ON;
             CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS artifacts (digest TEXT PRIMARY KEY, manifest TEXT, wasm BLOB);
             CREATE TABLE IF NOT EXISTS entities (name TEXT PRIMARY KEY, schema INTEGER);
             CREATE TABLE IF NOT EXISTS state (entity TEXT, key TEXT, value TEXT, PRIMARY KEY (entity, key));
             CREATE TABLE IF NOT EXISTS base_entities (name TEXT PRIMARY KEY, schema INTEGER, at INTEGER);
             CREATE INDEX IF NOT EXISTS base_age ON base_entities (at);
             CREATE TABLE IF NOT EXISTS base_state (entity TEXT, key TEXT, value TEXT, PRIMARY KEY (entity, key));
             CREATE TABLE IF NOT EXISTS outbox (seq INTEGER PRIMARY KEY AUTOINCREMENT, id TEXT UNIQUE, made_at INTEGER, subject TEXT, scope TEXT, method TEXT, path TEXT,
               headers TEXT, body TEXT, mode TEXT, state TEXT, status INTEGER, answer TEXT, attempts INTEGER DEFAULT 0, inputs TEXT,
               presented TEXT, said TEXT, touched TEXT, via TEXT, counted TEXT, over INTEGER, key TEXT);
             CREATE INDEX IF NOT EXISTS outbox_state ON outbox (state, mode);
             CREATE INDEX IF NOT EXISTS outbox_over ON outbox (over) WHERE over IS NOT NULL;
             CREATE TABLE IF NOT EXISTS grants (scope TEXT, token TEXT, subject TEXT, closed INTEGER, expires INTEGER, envelope TEXT, headers TEXT, pass TEXT, PRIMARY KEY (scope, token));
             CREATE TABLE IF NOT EXISTS reads (scope TEXT, path TEXT, at INTEGER, PRIMARY KEY (scope, path));
             CREATE TABLE IF NOT EXISTS sessions (scope TEXT PRIMARY KEY, headers TEXT, at INTEGER);
             CREATE TABLE IF NOT EXISTS docs (entity TEXT PRIMARY KEY, schema INTEGER, doc TEXT);
             CREATE TABLE IF NOT EXISTS numbers (key TEXT, lo INTEGER, hi INTEGER, next INTEGER);
             CREATE TABLE IF NOT EXISTS passed_on (id TEXT PRIMARY KEY, promised TEXT, sent INTEGER DEFAULT 0, at INTEGER);
             CREATE TABLE IF NOT EXISTS carried (seq INTEGER PRIMARY KEY AUTOINCREMENT, sender TEXT, tag TEXT, sealed TEXT, outcome TEXT, UNIQUE (sender, tag));
             CREATE TABLE IF NOT EXISTS vouched (name TEXT, subject TEXT, payload TEXT, signature TEXT, PRIMARY KEY (name, subject));
             CREATE TABLE IF NOT EXISTS offers (id TEXT PRIMARY KEY, subject TEXT, purpose TEXT, made INTEGER, expires INTEGER, slip TEXT);
             CREATE TABLE IF NOT EXISTS shown (id TEXT PRIMARY KEY, device TEXT, text TEXT, at INTEGER, request TEXT, slip TEXT);
             CREATE TABLE IF NOT EXISTS lent (name TEXT PRIMARY KEY);
             CREATE TABLE IF NOT EXISTS times (batch TEXT, key TEXT, span INTEGER, minute INTEGER, row TEXT, PRIMARY KEY (batch, key));
             CREATE TABLE IF NOT EXISTS guessed (name TEXT PRIMARY KEY);
             CREATE TABLE IF NOT EXISTS owed (name TEXT PRIMARY KEY, at INTEGER NOT NULL, owed TEXT NOT NULL);
             CREATE INDEX IF NOT EXISTS owed_at ON owed (at);
             CREATE TABLE IF NOT EXISTS unsent (name TEXT, id TEXT, by TEXT, at INTEGER, PRIMARY KEY (id, name)) WITHOUT ROWID;
             CREATE INDEX IF NOT EXISTS unsent_in ON unsent (name);
             CREATE TABLE IF NOT EXISTS base_unsent (name TEXT, id TEXT, by TEXT, at INTEGER, PRIMARY KEY (name, id)) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS lacked (id TEXT PRIMARY KEY) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS asked (name TEXT PRIMARY KEY, request TEXT, asked TEXT NOT NULL, at INTEGER NOT NULL, over INTEGER NOT NULL DEFAULT 0);
             CREATE INDEX IF NOT EXISTS asked_for ON asked (request);
             CREATE TABLE IF NOT EXISTS begun (id TEXT PRIMARY KEY, request TEXT NOT NULL, at INTEGER NOT NULL, said TEXT);",
        )?;
        // (A device that has kept changes since before they had it. It has it already: that is the error.)
        let _ = db.execute("ALTER TABLE outbox ADD COLUMN key TEXT", []);
        let _ = db.execute("ALTER TABLE asked ADD COLUMN place TEXT", []);
        Ok(Db(db, RefCell::default()))
    }

    /// Let go of everything this node was ever given, and of who used it, for good: what was
    /// deleted is overwritten. What was done here and not sent yet stays until it has been, and
    /// that it was removed stays too: a node that starts again is no less removed.
    pub fn let_go(&self) -> Result<(), String> {
        self.write_all(
            "BEGIN;
             DELETE FROM artifacts; DELETE FROM entities; DELETE FROM state; DELETE FROM base_entities; DELETE FROM base_state; DELETE FROM docs; DELETE FROM guessed; DELETE FROM lent; DELETE FROM owed; DELETE FROM unsent; DELETE FROM base_unsent; DELETE FROM lacked;
             DELETE FROM grants; DELETE FROM sessions; DELETE FROM reads; DELETE FROM numbers; DELETE FROM passed_on; DELETE FROM carried; DELETE FROM vouched; DELETE FROM offers; DELETE FROM shown; DELETE FROM times; DELETE FROM asked; DELETE FROM begun;
             DELETE FROM outbox WHERE state NOT IN ('pending', 'held');
             DELETE FROM meta WHERE key NOT IN ('app', 'origin', 'origin-key', 'origin-seal', 'latest', 'self', 'removed');
             COMMIT;
             VACUUM;
             PRAGMA wal_checkpoint(TRUNCATE);",
        )
    }
    /// Let go of who used this node, and of every copy it was given as them. What it runs stays: that
    /// is the application's, and the same for whoever is next. What was deleted is overwritten.
    pub fn let_go_of_whoever(&self) -> Result<(), String> {
        self.write_all(
            "BEGIN;
             DELETE FROM entities; DELETE FROM state; DELETE FROM base_entities; DELETE FROM base_state; DELETE FROM docs; DELETE FROM guessed; DELETE FROM lent; DELETE FROM owed; DELETE FROM unsent; DELETE FROM base_unsent; DELETE FROM lacked;
             DELETE FROM grants; DELETE FROM vouched; DELETE FROM offers; DELETE FROM shown; DELETE FROM outbox;
             DELETE FROM meta WHERE key = 'left';
             COMMIT;
             PRAGMA wal_checkpoint(TRUNCATE);",
        )
    }
    /// SQLite writes into a file beside the database first, and what was in there stays until it is written over:
    /// after this it is empty.
    pub fn leave_nothing_beside(&self) {
        let _ = self.write_all("PRAGMA wal_checkpoint(TRUNCATE)");
    }
    /// What was asked here lately, and as whom, is not to be asked for again.
    pub fn forget_sessions(&self) {
        let _ = self.write_all("DELETE FROM sessions; DELETE FROM reads;");
    }
    /// The same for what was waiting to be sent, once the origin has it.
    pub fn let_go_of_outbox(&self) -> Result<(), String> {
        self.write_all("DELETE FROM outbox; VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")
    }
    /// This node has another key than it had: what the origin signed for the old one is no use.
    pub fn forget_vouching(&self) {
        let _ = self.write_all("DELETE FROM grants; DELETE FROM vouched; DELETE FROM meta WHERE key IN ('enrolment', 'withdrawn', 'generation');");
    }

    pub fn meta(&self, key: &str) -> Option<String> {
        self.0.query_row("SELECT value FROM meta WHERE key = ?", [key], |r| r.get(0)).optional().ok().flatten()
    }
    pub fn unset_meta(&self, key: &str) {
        let _ = self.write("DELETE FROM meta WHERE key = ?", [key]);
    }
    pub fn set_meta(&self, key: &str, value: &str) {
        let _ = self.write("INSERT INTO meta (key, value) VALUES (?, ?) ON CONFLICT (key) DO UPDATE SET value = excluded.value", params![key, value]);
    }

    // ------------------------------------------------------------------ artifacts

    pub fn put_artifact(&self, digest: &str, manifest: &str, wasm: &[u8]) {
        let _ = self.write("INSERT OR REPLACE INTO artifacts (digest, manifest, wasm) VALUES (?, ?, ?)", params![digest, manifest, wasm]);
    }
    pub fn manifest(&self, digest: &str) -> Option<String> {
        self.0.query_row("SELECT manifest FROM artifacts WHERE digest = ?", [digest], |r| r.get(0)).optional().ok().flatten()
    }
    /// Its code, as it was published.
    pub fn artifact(&self, digest: &str) -> Option<Vec<u8>> {
        self.0.query_row("SELECT wasm FROM artifacts WHERE digest = ?", [digest], |r| r.get(0)).optional().ok().flatten()
    }
    /// And how much of it there is.
    pub fn artifact_size(&self, digest: &str) -> u64 {
        self.0.query_row("SELECT LENGTH(wasm) FROM artifacts WHERE digest = ?", [digest], |r| r.get::<_, i64>(0)).map_or(0, |size| size as u64)
    }
    pub fn digests(&self) -> Vec<String> {
        self.list("SELECT digest FROM artifacts ORDER BY digest")
    }
    /// Forget the artifacts no component embedded here uses any more.
    pub fn keep_artifacts(&self, wanted: &[String]) {
        for digest in self.digests() {
            if !wanted.contains(&digest) {
                let _ = self.write("DELETE FROM artifacts WHERE digest = ?", [&digest]);
            }
        }
    }

    fn list(&self, sql: &str) -> Vec<String> {
        let Ok(mut q) = self.0.prepare(sql) else { return Vec::new() };
        let rows = q.query_map([], |r| r.get::<_, String>(0)).map(|rows| rows.flatten().collect()).unwrap_or_default();
        rows
    }

    // ------------------------------------------------------------------ entities

    /// Does this node hold a copy of the entity? One it holds and that is empty is not the
    /// same as one it does not hold: the first can be read and written, the second cannot.
    pub fn holds(&self, entity: &str) -> Option<Option<u32>> {
        self.0.query_row("SELECT schema FROM entities WHERE name = ?", [entity], |r| r.get::<_, Option<u32>>(0)).optional().ok().flatten()
    }
    /// Begin an entity here: held, and empty. Only for a kind whose team said it may begin
    /// away from the origin.
    pub fn begin(&self, entity: &str) {
        let _ = self.write("INSERT OR IGNORE INTO entities (name, schema) VALUES (?, NULL)", [entity]);
        self.guess(entity);
    }
    /// What an entity says here is not what the origin last gave: it was written here since.
    fn guess(&self, entity: &str) {
        let _ = self.write("INSERT OR IGNORE INTO guessed (name) VALUES (?)", [entity]);
    }
    pub fn set_schema(&self, entity: &str, schema: u32) {
        let _ = self.write("UPDATE entities SET schema = ? WHERE name = ?", params![schema, entity]);
    }
    pub fn entities(&self) -> Vec<String> {
        self.list("SELECT name FROM entities ORDER BY name")
    }
    /// What this node asks the origin for a copy of: what it holds, but for what a person's
    /// device only lent it by showing it. That is let go of when the origin is next asked.
    ///
    /// An enrolled node holds everything that was ever made at it, and does not ask for all of
    /// them each time. With `anew` it asks for what was written here since the origin gave it
    /// (that is a guess until the origin says), for what another node gave it with changes in it that the
    /// origin had not heard of, for what is settled by merge, and for that many of the others: those it asked for longest ago. What its reads touch, the origin adds.
    pub fn kept(&self, anew: Option<usize>) -> Vec<String> {
        let old = anew.map(|some| format!("AND (name IN (SELECT name FROM guessed) OR name IN (SELECT entity FROM docs) OR name IN (SELECT name FROM base_unsent) OR name IN (SELECT name FROM base_entities ORDER BY at LIMIT {some}))")).unwrap_or_default();
        self.list(&format!("SELECT name FROM entities WHERE (name NOT IN (SELECT name FROM lent) OR name IN (SELECT name FROM base_entities)) {old} ORDER BY name"))
    }
    /// What an entity keeps under a key. An error is not the same as nothing: it is there, perhaps, and
    /// cannot be read.
    pub fn state_get(&self, entity: &str, key: &str) -> Result<Option<Value>, String> {
        let text: Option<String> = self.0.query_row("SELECT value FROM state WHERE entity = ? AND key = ?", [entity, key], |r| r.get(0)).optional().map_err(|e| e.to_string())?;
        text.map(|t| serde_json::from_str(&t).map_err(|e| e.to_string())).transpose()
    }
    /// Store a value, and say whether that changed anything. Storing what is stored already is no write.
    pub fn state_put(&self, entity: &str, key: &str, value: &Value) -> Result<bool, String> {
        if self.state_get(entity, key)?.as_ref() == Some(value) {
            return Ok(false);
        }
        self.write("INSERT OR REPLACE INTO state (entity, key, value) VALUES (?, ?, ?)", params![entity, key, value.to_string()])?;
        self.guess(entity);
        Ok(true)
    }
    pub fn state_delete(&self, entity: &str, key: &str) -> Result<bool, String> {
        let had = self.write("DELETE FROM state WHERE entity = ? AND key = ?", [entity, key])? > 0;
        if had {
            self.guess(entity);
        }
        Ok(had)
    }
    pub fn state_list(&self, entity: &str, prefix: &str) -> Result<Vec<(String, Value)>, String> {
        let list = || -> rusqlite::Result<Vec<(String, String)>> { self.0.prepare("SELECT key, value FROM state WHERE entity = ? ORDER BY key")?.query_map([entity], |r| Ok((r.get(0)?, r.get(1)?)))?.collect() };
        let all = list().map_err(|e| e.to_string())?;
        all.into_iter().filter(|(k, _)| k.starts_with(prefix)).map(|(k, v)| serde_json::from_str(&v).map(|v| (k, v)).map_err(|e| e.to_string())).collect()
    }

    /// Take the origin's copy of some entities, given at `at`, as the truth: what this node
    /// guessed is dropped. Entities the origin did not mention stay as they were last given.
    /// Says whether one of them had something in it and has nothing now: it went at the origin.
    /// `all`: whatever else was written here goes back to what the origin gave as well. Otherwise only these do: the origin said nothing of the others.
    /// `all`: it was asked for all of them, and only these stay as they are here, whatever was guessed in them. None: it is about these entities alone.
    pub fn take_copy(&self, entities: &[(String, Option<u32>, Vec<(String, Value)>)], at: u64, all: Option<&BTreeSet<String>>) -> bool {
        let mut went = false;
        for (name, schema, state) in entities {
            self.guess(name);
            let _ = self.write("INSERT OR REPLACE INTO base_entities (name, schema, at) VALUES (?, ?, ?)", params![name, schema, at as i64]);
            let _ = self.write("DELETE FROM base_unsent WHERE name = ?", [name]);
            let had = self.write("DELETE FROM base_state WHERE entity = ?", [name]).unwrap_or_default();
            went |= had > 0 && state.is_empty();
            for (key, value) in state {
                let _ = self.write("INSERT INTO base_state (entity, key, value) VALUES (?, ?, ?)", params![name, key, value.to_string()]);
            }
        }
        match all {
            Some(stay) => self.drop_guesses(stay),
            None => self.goes_back("SELECT value FROM json_each(?1)", &serde_json::json!(entities.iter().map(|(name, ..)| name).collect::<Vec<_>>())),
        }
        went
    }
    /// Stop holding entities the origin now refuses a copy of. Says whether anything of them was here.
    pub fn forget(&self, names: &[String]) -> bool {
        let mut went = 0;
        for name in names {
            for (table, which) in [("base_entities", "name"), ("entities", "name"), ("base_state", "entity"), ("state", "entity"), ("docs", "entity"), ("vouched", "name"), ("owed", "name"), ("unsent", "name"), ("base_unsent", "name")] {
                went += self.write(&format!("DELETE FROM {table} WHERE {which} = ?"), [name]).unwrap_or_default();
            }
        }
        went > 0
    }
    /// Put what was written here back to what the origin last gave: it was a guess. What is
    /// still waiting to be sent is then run again on top (the node does that).
    /// A record that is settled by merge is no guess: it reads as its record says.
    /// Those in `stay` are left alone. The origin was told of some of what was written in them, and that waits no more: nobody would do it again.
    pub fn drop_guesses(&self, stay: &BTreeSet<String>) {
        let stay = serde_json::json!(stay);
        let _ = self.write("INSERT OR IGNORE INTO guessed (name) SELECT name FROM lent WHERE name NOT IN (SELECT value FROM json_each(?1))", [stay.to_string()]);
        self.goes_back("SELECT name FROM guessed WHERE name NOT IN (SELECT value FROM json_each(?1))", &stay);
        for (entity, schema, doc) in self.docs() {
            self.show(&entity, schema, &doc);
        }
    }
    fn goes_back(&self, which: &str, names: &Value) {
        let names = names.to_string();
        let _ = back(which).iter().try_for_each(|sql| self.write(sql, [&names]).map(drop));
    }

    // ------------------------------------------------------------------ what is in a copy already

    /// The changes in this record, as it is here, that the origin had not heard of when they came into it, by the node that carried
    /// each out: this one, or another that gave a copy with that in it. Their names and when that was, and nothing else of them.
    /// Those in a plain record go with the copy: the origin's next one has none. Those in one that is settled by merge go when the
    /// origin has heard of them (`heard_of`).
    pub fn unsent(&self, entity: &str) -> Unsent {
        let rows = || -> rusqlite::Result<Vec<(String, String, i64)>> { self.0.prepare("SELECT by, id, at FROM unsent WHERE name = ?")?.query_map([entity], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect() };
        let mut all = Unsent::new();
        for (by, id, at) in rows().unwrap_or_default() {
            all.entry(by).or_default().insert(id, at as u64);
        }
        all
    }
    /// The records here that have this change in them, and which node carried it out.
    pub fn having(&self, id: &str) -> BTreeMap<String, String> {
        let rows = || -> rusqlite::Result<BTreeMap<String, String>> { self.0.prepare("SELECT name, by FROM unsent WHERE id = ?")?.query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?.collect() };
        rows().unwrap_or_default()
    }
    /// These changes are in the record now. `copy`: they were in the copy of it that was just taken, and are in it whatever is done
    /// here on top is dropped.
    pub fn has_now(&self, entity: &str, these: &Unsent, copy: bool) {
        for (by, ids) in these {
            for (id, at) in ids {
                for table in if copy { &["base_unsent", "unsent"][..] } else { &["unsent"] } {
                    let _ = self.write(&format!("INSERT OR IGNORE INTO {table} (name, id, by, at) VALUES (?, ?, ?, ?)"), params![entity, id, by, *at as i64]);
                }
            }
        }
    }
    /// The changes in records settled by merge that the origin may not have heard of, and in which records each is. Not those that
    /// this node has still to tell it. (It goes on saying so of one that nobody ever tells the origin, for a month.)
    pub fn to_be_heard(&self, now: u64) -> BTreeMap<String, Vec<String>> {
        let _ = self.write("DELETE FROM unsent WHERE at < ?", [now.saturating_sub(OVER_MS) as i64]);
        let rows = || -> rusqlite::Result<Vec<(String, String)>> {
            self.0.prepare("SELECT id, name FROM unsent WHERE name IN (SELECT entity FROM docs) AND id NOT IN (SELECT id FROM outbox WHERE state IN ('pending', 'held')) ORDER BY id LIMIT 2000")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect()
        };
        let mut all: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (id, name) in rows().unwrap_or_default() {
            all.entry(id).or_default().push(name);
        }
        all
    }
    /// The origin has heard of this change, and has these records with it.
    pub fn heard_of(&self, id: &str, names: &[String]) {
        for name in names {
            let _ = self.write("DELETE FROM unsent WHERE id = ? AND name = ?", [id, name]);
        }
    }

    // ------------------------------------------------------------------ what follows a change

    /// What is owed here of runs after an entity's changes (framework/core/src/after.rs).
    pub fn owed(&self, entity: &str) -> Option<Owed> {
        let text: Option<String> = self.0.query_row("SELECT owed FROM owed WHERE name = ?", [entity], |r| r.get(0)).optional().ok().flatten();
        text.and_then(|t| serde_json::from_str(&t).ok())
    }
    /// None, or one that is over: nothing is owed any more.
    pub fn owe(&self, entity: &str, owed: Option<&Owed>) {
        let _ = match owed.and_then(|owed| Some((owed, owed.at?))) {
            Some((owed, at)) => self.write("INSERT OR REPLACE INTO owed (name, at, owed) VALUES (?, ?, ?)", params![entity, at as i64, serde_json::to_string(owed).unwrap_or_default()]),
            None => self.write("DELETE FROM owed WHERE name = ?", [entity]),
        };
    }
    /// The entity for which one has been due for the longest time, but for these.
    pub fn due(&self, now: u64, but: &[String]) -> Option<String> {
        self.0.query_row("SELECT name FROM owed WHERE at <= ? AND name NOT IN (SELECT value FROM json_each(?)) ORDER BY at LIMIT 1", params![now as i64, serde_json::json!(but).to_string()], |r| r.get(0)).optional().ok().flatten()
    }

    // ------------------------------------------------------------------ records settled by merge

    pub fn doc(&self, entity: &str) -> Option<Doc> {
        let text: Option<String> = self.0.query_row("SELECT doc FROM docs WHERE entity = ?", [entity], |r| r.get(0)).optional().ok().flatten();
        text.and_then(|t| serde_json::from_str(&t).ok())
    }
    pub fn docs(&self) -> Vec<(String, Option<u32>, Doc)> {
        let Ok(mut q) = self.0.prepare("SELECT entity, schema, doc FROM docs ORDER BY entity") else { return Vec::new() };
        let rows: Vec<(String, Option<u32>, String)> = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map(|rows| rows.flatten().collect()).unwrap_or_default();
        rows.into_iter().filter_map(|(entity, schema, doc)| serde_json::from_str(&doc).ok().map(|doc| (entity, schema, doc))).collect()
    }
    /// Keep a record, without touching the state it reads as.
    pub fn put_doc(&self, entity: &str, schema: Option<u32>, doc: &Doc) {
        let _ = self.write("INSERT OR REPLACE INTO docs (entity, schema, doc) VALUES (?, ?, ?)", params![entity, schema, serde_json::to_string(doc).unwrap_or_default()]);
    }
    /// Make an entity's state what its record says.
    pub fn show(&self, entity: &str, schema: Option<u32>, doc: &Doc) {
        let _ = self.write("INSERT OR REPLACE INTO entities (name, schema) VALUES (?, ?)", params![entity, schema]);
        let _ = self.write("DELETE FROM state WHERE entity = ?", [entity]);
        for (key, value) in merge::view(doc) {
            let _ = self.write("INSERT INTO state (entity, key, value) VALUES (?, ?, ?)", params![entity, key, value.to_string()]);
        }
    }

    // ------------------------------------------------------------------ numbers

    /// Numbers the origin gave this node to hand out: `lo` up to but not including `hi`.
    pub fn add_block(&self, key: &str, lo: u64, hi: u64) {
        let _ = self.write("INSERT INTO numbers (key, lo, hi, next) VALUES (?, ?, ?, ?)", params![key, lo as i64, hi as i64, lo as i64]);
    }
    /// How many numbers of a sequence are left here.
    pub fn numbers_left(&self, key: &str) -> u64 {
        self.0.query_row("SELECT COALESCE(SUM(hi - next), 0) FROM numbers WHERE key = ?", [key], |r| r.get::<_, i64>(0)).unwrap_or(0) as u64
    }
    /// Hand out the next number of a sequence. It is used up whatever becomes of the request
    /// it was for.
    pub fn draw(&self, key: &str) -> Option<u64> {
        let (row, next): (i64, i64) = self.0.query_row("SELECT rowid, next FROM numbers WHERE key = ? AND next < hi ORDER BY lo LIMIT 1", [key], |r| Ok((r.get(0)?, r.get(1)?))).optional().ok().flatten()?;
        self.write("UPDATE numbers SET next = next + 1 WHERE rowid = ?", [row]).ok()?;
        let _ = self.write("DELETE FROM numbers WHERE next >= hi", []);
        Some(next as u64)
    }

    /// Have back a number that was set aside and not used: it is the next one handed out.
    pub fn give_back(&self, key: &str, n: u64) {
        if self.write("UPDATE numbers SET next = next - 1 WHERE key = ? AND next = ? AND lo <= ?", params![key, n as i64 + 1, n as i64]).unwrap_or(0) == 0 {
            self.add_block(key, n, n + 1);
        }
    }

    /// Keep what a change that is passed on is to be given, until it is answered. One that was
    /// passed on before is given the same again.
    pub fn pass(&self, id: &str, make: impl FnOnce() -> Promised, now: u64) -> Promised {
        let had: Option<String> = self.0.query_row("SELECT promised FROM passed_on WHERE id = ?", [id], |r| r.get(0)).optional().ok().flatten();
        if let Some(promised) = had.and_then(|text| serde_json::from_str(&text).ok()) {
            return promised;
        }
        let promised = make();
        let _ = self.write("DELETE FROM passed_on WHERE at < ?", [now.saturating_sub(PASSED_MS) as i64]);
        let _ = self.write("INSERT OR REPLACE INTO passed_on (id, promised, at) VALUES (?, ?, ?)", params![id, serde_json::to_string(&promised).unwrap_or_default(), now as i64]);
        promised
    }
    /// It is about to be sent; or was not, after all. Says whether it had been before.
    pub fn passing(&self, id: &str, sent: bool) -> bool {
        let before = self.was_passed(id);
        let _ = self.write("UPDATE passed_on SET sent = ? WHERE id = ?", params![sent, id]);
        before
    }
    /// Whether the origin may have heard of it, and has not answered.
    pub fn was_passed(&self, id: &str) -> bool {
        self.0.query_row("SELECT sent FROM passed_on WHERE id = ?", [id], |r| r.get(0)).optional().ok().flatten().unwrap_or(false)
    }
    /// It was run here, or the origin answered: there is no more to keep.
    pub fn passed(&self, id: &str) {
        let _ = self.write("DELETE FROM passed_on WHERE id = ?", [id]);
    }

    // ------------------------------------------------------------------ what was asked outside

    /// What was asked under this name, and what was said to it. And whether that is all there will be: if not, somebody asks it just now, or was stopped
    /// while they did.
    pub fn asked(&self, name: &str) -> Option<(AskedOutside, bool)> {
        self.0.query_row("SELECT asked, over FROM asked WHERE name = ?", [name], |r| Ok((r.get::<_, String>(0)?, r.get(1)?))).optional().ok().flatten().and_then(|(text, over)| Some((serde_json::from_str(&text).ok()?, over)))
    }
    /// All that was asked for a change.
    pub fn asked_for(&self, request: &str) -> Vec<AskedOutside> {
        let Ok(mut q) = self.0.prepare("SELECT asked FROM asked WHERE request = ? ORDER BY rowid") else { return Vec::new() };
        let rows: Vec<String> = q.query_map([request], |r| r.get(0)).map(|rows| rows.flatten().collect()).unwrap_or_default();
        rows.iter().filter_map(|text| serde_json::from_str(text).ok()).collect()
    }
    /// In short, the address where that was asked, if it is known.
    pub fn asked_where(&self, name: &str) -> Option<String> {
        self.0.query_row("SELECT place FROM asked WHERE name = ?", [name], |r| r.get(0)).optional().ok().flatten().flatten()
    }
    /// This is about to be asked there, for this change, if it is for one that is done here. If something may be done there, the change is gone on with
    /// should this node stop in between.
    pub fn asks(&self, asked: &AskedOutside, place: &str, of: Option<&Queued>, now: u64) -> Result<(), String> {
        let text = |it: serde_json::Result<String>| it.map_err(|e| e.to_string());
        self.write("DELETE FROM begun WHERE at < ? AND said IS NOT NULL", [now.saturating_sub(ASKED_MS) as i64])?;
        self.write("DELETE FROM asked WHERE at < ? AND NOT EXISTS (SELECT 1 FROM begun WHERE id = asked.request)", [now.saturating_sub(ASKED_MS) as i64])?;
        self.write("INSERT OR REPLACE INTO asked (name, request, asked, at, over, place) VALUES (?, ?, ?, ?, 0, ?)", params![asked.name, of.map(|q| &q.id), text(serde_json::to_string(asked))?, now as i64, place])?;
        if let Some(q) = of.filter(|_| asked.changes) {
            self.write("INSERT INTO begun (id, request, at) VALUES (?, ?, ?) ON CONFLICT (id) DO UPDATE SET at = excluded.at", params![q.id, text(serde_json::to_string(q))?, now as i64])?;
        }
        Ok(())
    }
    /// That is what was said to it.
    pub fn heard(&self, asked: &AskedOutside) {
        let _ = self.write("UPDATE asked SET asked = ?, over = 1 WHERE name = ?", params![serde_json::to_string(asked).unwrap_or_default(), asked.name]);
    }
    /// Nobody was asked after all.
    pub fn unasked(&self, name: &str) {
        let _ = self.write("DELETE FROM asked WHERE name = ?", [name]);
    }
    /// The changes that asked something outside, and are not over.
    pub fn begun(&self) -> Vec<Queued> {
        let Ok(mut q) = self.0.prepare("SELECT request FROM begun WHERE said IS NULL ORDER BY at") else { return Vec::new() };
        let rows: Vec<String> = q.query_map([], |r| r.get(0)).map(|rows| rows.flatten().collect()).unwrap_or_default();
        rows.iter().filter_map(|text| serde_json::from_str(text).ok()).collect()
    }
    pub fn is_begun(&self, id: &str) -> bool {
        self.0.query_row("SELECT EXISTS (SELECT 1 FROM begun WHERE id = ? AND said IS NULL)", [id], |r| r.get(0)).unwrap_or(false)
    }
    /// It is over, and nothing was done outside for it.
    pub fn forgets(&self, id: &str) {
        let _ = self.write("DELETE FROM asked WHERE request = ?", [id]);
        self.over(id, None);
    }
    /// It is over. It came to nothing (`said`), and to that it comes for whoever sends it again: what was done for it outside was undone, and would be taken
    /// for done if it was asked for under the same names.
    pub fn over(&self, id: &str, said: Option<(u16, &str)>) {
        let _ = match said {
            Some((status, body)) => self.write("UPDATE begun SET said = ? WHERE id = ?", params![serde_json::json!({ "status": status, "body": body }).to_string(), id]),
            None => self.write("DELETE FROM begun WHERE id = ?", [id]),
        };
    }

    // ------------------------------------------------------------------ carried for other nodes

    /// Keep a request another node made, sealed, until the origin can be given it. `tag` names
    /// it without saying anything of it, so the same request handed over twice is kept once.
    /// Says whether there was room. Anybody can be as many senders as they like, so it is not
    /// enough that each has a share: whoever's this machine is needs its disk for something else.
    pub fn carry(&self, sender: &str, tag: &str, sealed: &str) -> bool {
        if sealed.len() > CARRIED_BYTES || self.carrying(Some(sender)) >= CARRIED {
            return false;
        }
        let full = || self.0.query_row("SELECT COUNT(*), COALESCE(SUM(octet_length(sealed) + COALESCE(octet_length(outcome), 0)), 0) FROM carried", [], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))
            .map_or(true, |(many, bytes)| many as u64 >= CARRIED_IN_ALL || bytes as usize + sealed.len() > CARRIED_BYTES_IN_ALL);
        while full() {
            // What became of one, that nobody came for since, is let go of: whoever made it is told again.
            if !self.write("DELETE FROM carried WHERE seq = (SELECT MIN(seq) FROM carried WHERE outcome IS NOT NULL)", []).is_ok_and(|gone| gone > 0) {
                return false;
            }
        }
        self.write("INSERT OR IGNORE INTO carried (sender, tag, sealed) VALUES (?, ?, ?)", params![sender, tag, sealed]).is_ok()
    }
    /// How many requests are being carried for a sender (None: for anyone).
    pub fn carrying(&self, sender: Option<&str>) -> u64 {
        match sender {
            Some(sender) => self.0.query_row("SELECT COUNT(*) FROM carried WHERE sender = ?", [sender], |r| r.get::<_, i64>(0)),
            None => self.0.query_row("SELECT COUNT(*) FROM carried", [], |r| r.get::<_, i64>(0)),
        }.unwrap_or(0) as u64
    }
    /// What has not been given to the origin yet: (row, sealed), from after a row on. As much of it as is
    /// said at once.
    pub fn to_forward(&self, after: i64) -> Vec<(i64, String)> {
        let Ok(mut q) = self.0.prepare("SELECT seq, sealed FROM carried WHERE outcome IS NULL AND seq > ? ORDER BY seq LIMIT 200") else { return Vec::new() };
        let mut size = 0;
        let mut fits = |sealed: &String| {
            size += sealed.len();
            size == sealed.len() || size <= AT_ONCE_BYTES
        };
        let rows = q.query_map([after], |r| Ok((r.get(0)?, r.get(1)?))).map(|rows| rows.flatten().take_while(|(_, sealed)| fits(sealed)).collect()).unwrap_or_default();
        rows
    }
    /// What became of one, sealed for the node that made it; or nothing, if the origin could
    /// make nothing of it: then it is dropped.
    pub fn forwarded(&self, row: i64, outcome: Option<&str>) {
        let _ = match outcome {
            Some(outcome) => self.write("UPDATE carried SET outcome = ?, sealed = '' WHERE seq = ?", params![outcome, row]),
            None => self.write("DELETE FROM carried WHERE seq = ?", [row]),
        };
    }
    /// The outcomes waiting for a sender. Handing them over is the end of carrying them.
    pub fn hand_back(&self, sender: &str) -> Vec<String> {
        let Ok(mut q) = self.0.prepare("SELECT outcome FROM carried WHERE sender = ? AND outcome IS NOT NULL ORDER BY seq") else { return Vec::new() };
        let rows: Vec<String> = q.query_map([sender], |r| r.get(0)).map(|rows| rows.flatten().collect()).unwrap_or_default();
        let _ = self.write("DELETE FROM carried WHERE sender = ? AND outcome IS NOT NULL", [sender]);
        rows
    }

    // ------------------------------------------------------------------ shown to someone

    /// What the origin signed of a record, with its latest copy: whatever it signed of it before is over.
    pub fn put_vouched(&self, name: &str, signed: Option<(&str, &Vouched)>) {
        let _ = self.write("DELETE FROM vouched WHERE name = ?", [name]);
        if let Some((subject, v)) = signed {
            let _ = self.write("INSERT INTO vouched (name, subject, payload, signature) VALUES (?, ?, ?, ?)", params![name, subject, v.payload, v.signature]);
        }
    }
    pub fn vouched(&self, name: &str, subject: &str) -> Option<Vouched> {
        self.0.query_row("SELECT payload, signature FROM vouched WHERE name = ? AND subject = ?", [name, subject], |r| Ok(Vouched { payload: r.get(0)?, signature: r.get(1)? })).optional().ok().flatten()
    }

    /// Keep something the person here showed. False: that id was used before.
    pub fn put_offer(&self, o: &Offer) -> bool {
        self.write("INSERT OR IGNORE INTO offers (id, subject, purpose, made, expires) VALUES (?, ?, ?, ?, ?)", params![o.id, o.subject, o.purpose.to_string(), o.made as i64, o.expires as i64]).unwrap_or(0) == 1
    }
    /// What one person showed, newest first.
    pub fn offers(&self, subject: &str) -> Vec<Offer> {
        let Ok(mut q) = self.0.prepare("SELECT id, subject, purpose, made, expires, slip FROM offers WHERE subject = ? ORDER BY made DESC LIMIT 50") else { return Vec::new() };
        let rows = q.query_map([subject], |r| {
            Ok(Offer {
                id: r.get(0)?, subject: r.get(1)?, purpose: serde_json::from_str(&r.get::<_, String>(2)?).unwrap_or(Value::Null), made: r.get::<_, i64>(3)? as u64, expires: r.get::<_, i64>(4)? as u64,
                slip: r.get::<_, Option<String>>(5)?.and_then(|s| serde_json::from_str(&s).ok()),
            })
        }).map(|rows| rows.flatten().collect()).unwrap_or_default();
        rows
    }
    pub fn answer_offer(&self, id: &str, slip: &Value) {
        let _ = self.write("UPDATE offers SET slip = ? WHERE id = ?", params![slip.to_string(), id]);
    }

    /// Keep what another person's device showed here. What is already kept under that id stays.
    pub fn put_seen(&self, s: &Seen) {
        let _ = self.write("INSERT OR IGNORE INTO shown (id, device, text, at) VALUES (?, ?, ?, ?)", params![s.id, s.device, s.text, s.at as i64]);
    }
    pub fn seen(&self, id: &str) -> Option<Seen> {
        self.0.query_row("SELECT id, device, text, at, request, slip FROM shown WHERE id = ?", [id], |r| {
            Ok(Seen { id: r.get(0)?, device: r.get(1)?, text: r.get(2)?, at: r.get::<_, i64>(3)? as u64, request: r.get(4)?, slip: r.get(5)? })
        }).optional().ok().flatten()
    }
    /// A consent was used, for this request: it is good for no other.
    pub fn use_seen(&self, id: &str, request: &str) {
        let _ = self.write("UPDATE shown SET request = COALESCE(request, ?) WHERE id = ?", [request, id]);
    }
    pub fn give_slip(&self, id: &str, code: &str) {
        let _ = self.write("UPDATE shown SET slip = ? WHERE id = ?", [code, id]);
    }
    /// Let go of what people showed here before `before`: who they are and what they bought is
    /// kept no longer than it is of use. That a consent was used is kept, without what it said.
    pub fn forget_seen(&self, before: u64) {
        let _ = self.write("DELETE FROM shown WHERE at < ? AND request IS NULL", [before as i64]);
        let _ = self.write("UPDATE shown SET text = '', slip = NULL WHERE at < ?", [before as i64]);
    }

    /// Hold a copy another person's device showed, until this node can ask the origin for its
    /// own. `at` is when the origin made it, `synced` when this node last took copies. What is
    /// held already stays, unless it is older and nothing was done to it here since.
    pub fn take_shown(&self, name: &str, schema: Option<u32>, state: &[(String, Value)], at: u64, synced: u64) {
        if self.holds(name).is_some() {
            let same = |table: &str| -> Vec<(String, String)> {
                let Ok(mut q) = self.0.prepare(&format!("SELECT key, value FROM {table} WHERE entity = ? ORDER BY key")) else { return Vec::new() };
                let rows = q.query_map([name], |r| Ok((r.get(0)?, r.get(1)?))).map(|rows| rows.flatten().collect()).unwrap_or_default();
                rows
            };
            let is_base = self.0.query_row("SELECT 1 FROM base_entities WHERE name = ?", [name], |_| Ok(())).is_ok();
            if at <= synced || !is_base || same("state") != same("base_state") {
                return;
            }
        }
        let _ = self.write("INSERT OR REPLACE INTO entities (name, schema) VALUES (?, ?)", params![name, schema]);
        let _ = self.write("INSERT OR IGNORE INTO lent (name) VALUES (?)", [name]);
        let _ = self.write("DELETE FROM unsent WHERE name = ?", [name]);
        let _ = self.write("DELETE FROM state WHERE entity = ?", [name]);
        for (key, value) in state {
            let _ = self.write("INSERT INTO state (entity, key, value) VALUES (?, ?, ?)", params![name, key, value.to_string()]);
        }
    }

    // ------------------------------------------------------------------ outbox

    /// Keep a request until the origin has been given it. An error: it is not kept.
    pub fn enqueue(&self, q: &Queued) -> Result<(), String> {
        self.write(
            "INSERT INTO outbox (id, made_at, subject, scope, method, path, headers, body, mode, state, inputs, presented, touched, via, counted, key) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 'pending', ?, ?, ?, ?, ?, ?)",
            params![q.id, q.made_at as i64, q.subject, q.scope, q.method, q.path, q.headers.to_string(), q.body, q.mode, q.inputs, q.presented, q.touched.as_ref().map(|t| serde_json::json!(t).to_string()), q.via.as_ref().map(Value::to_string), serde_json::json!(q.counted).to_string(), q.key],
        ).map(drop)
    }
    /// It was run again, on newer copies: what it touched then counts as well.
    pub fn touched(&self, q: &Queued, now: Touched) {
        let Some(mut all) = q.touched.clone() else { return };
        for (name, wrote) in now {
            *all.entry(name).or_default() |= wrote;
        }
        if q.touched.as_ref() != Some(&all) {
            let _ = self.write("UPDATE outbox SET touched = ? WHERE id = ?", params![serde_json::json!(all).to_string(), q.id]);
        }
    }
    /// The copies here lack this change, which was done already: on older ones, or at another node for whoever uses this one. It is done
    /// again on them before anything else is (`Node::redo`). Stored with what makes it so, or a node that ends in between would go on
    /// from records without it.
    pub fn lacks(&self, id: &str) -> Result<(), String> {
        self.write("INSERT OR IGNORE INTO lacked (id) VALUES (?)", [id]).map(drop)
    }
    /// What the copies here lack, in the order in which it was done.
    pub fn lacked(&self) -> Vec<Queued> {
        self.queued("WHERE id IN (SELECT id FROM lacked)", [])
    }
    /// They have it, or it is not to be done here after all. Says whether they lacked it.
    pub fn lacks_no_more(&self, id: &str) -> bool {
        self.write("DELETE FROM lacked WHERE id = ?", [id]).is_ok_and(|n| n > 0)
    }
    /// There are copies of everything from here on, with all in them that was not said to wait still.
    pub fn lacks_nothing(&self) -> Result<(), String> {
        self.write("DELETE FROM lacked", []).map(drop)
    }
    /// Whether something was done here that the origin has yet to hear of, before anything else is asked of it. `own`: on
    /// somebody's own device that goes for what is only kept here for the origin as well.
    pub fn ahead(&self, own: bool) -> bool {
        self.0.query_row("SELECT EXISTS (SELECT 1 FROM outbox WHERE state = 'pending' AND (mode = 'run' OR (? AND mode = 'queue')) AND attempts < ?)", params![own, TRIES], |r| r.get(0)).unwrap_or(false)
    }
    /// Whether anything that came after this one is still to be sent.
    pub fn owes(&self, after: i64) -> bool {
        self.0.query_row("SELECT EXISTS (SELECT 1 FROM outbox WHERE state = 'pending' AND mode <> 'with' AND seq > ?)", [after], |r| r.get(0)).unwrap_or(false)
    }
    /// What the node answered when it ran a request itself, for whoever asks again because the
    /// answer did not reach them.
    pub fn say(&self, id: &str, status: u16, body: &str) {
        let _ = self.write("UPDATE outbox SET said = ? WHERE id = ?", params![serde_json::json!({ "status": status, "body": body }).to_string(), id]);
    }
    pub fn said(&self, id: &str) -> Option<Value> {
        let said = |sql: &str| self.0.query_row(sql, [id], |r| r.get::<_, Option<String>>(0)).ok().flatten().and_then(|text| serde_json::from_str(&text).ok());
        said("SELECT said FROM outbox WHERE id = ?").or_else(|| said("SELECT said FROM begun WHERE id = ?"))
    }
    /// What became at the origin of a request that was kept here, once that is known.
    pub fn became(&self, id: &str) -> Option<(u16, String)> {
        self.0.query_row("SELECT status, answer FROM outbox WHERE id = ? AND state <> 'pending' AND status IS NOT NULL", [id], |r| Ok((r.get::<_, i64>(0)? as u16, r.get::<_, Option<String>>(1)?.unwrap_or_default()))).ok()
    }
    /// All that was done here, as far back as it is remembered, or what is in one state.
    pub fn outbox(&self, only: Option<&str>) -> Vec<Queued> {
        match only {
            Some(state) => self.queued("WHERE state = ?", [state]),
            None => self.queued("", []),
        }
    }
    /// What the origin has still to answer for.
    pub fn waiting(&self) -> Vec<Queued> {
        self.queued("WHERE state IN ('pending', 'held')", [])
    }
    pub fn request(&self, id: &str) -> Option<Queued> {
        self.queued("WHERE id = ?", [id]).pop()
    }
    /// How many there are in each state. `all`: of what waits, also what another node has, and sends on.
    pub fn states(&self, all: bool) -> BTreeMap<String, u64> {
        let count = || -> rusqlite::Result<BTreeMap<String, u64>> { self.0.prepare("SELECT state, COUNT(*) FROM outbox WHERE ? OR state <> 'pending' OR mode <> 'with' GROUP BY state")?.query_map([all], |r| Ok((r.get(0)?, r.get::<_, i64>(1)? as u64)))?.collect() };
        count().unwrap_or_default()
    }
    fn queued(&self, which: &str, with: impl rusqlite::Params) -> Vec<Queued> {
        let sql = format!("SELECT seq, id, made_at, subject, scope, method, path, headers, body, mode, state, status, answer, attempts, inputs, presented, touched, via, counted, key FROM outbox {which} ORDER BY seq");
        let Ok(mut q) = self.0.prepare(&sql) else { return Vec::new() };
        q
            .query_map(with, |r| {
                Ok(Queued {
                    seq: r.get(0)?, id: r.get(1)?, key: r.get(19)?, made_at: r.get::<_, i64>(2)? as u64, subject: r.get(3)?, scope: r.get(4)?, method: r.get(5)?, path: r.get(6)?,
                    headers: serde_json::from_str(&r.get::<_, String>(7)?).unwrap_or(Value::Null), body: r.get(8)?, mode: r.get(9)?, state: r.get(10)?,
                    status: r.get::<_, Option<i64>>(11)?.map(|s| s as u16), answer: r.get(12)?, attempts: r.get::<_, i64>(13)? as u32,
                    inputs: r.get(14)?, presented: r.get(15)?,
                    touched: r.get::<_, Option<String>>(16)?.and_then(|text| serde_json::from_str(&text).ok()),
                    via: r.get::<_, Option<String>>(17)?.and_then(|text| serde_json::from_str(&text).ok()),
                    counted: serde_json::from_str(&r.get::<_, String>(18)?).unwrap_or_default(),
                })
            })
            .map(|rows| rows.flatten().collect())
            .unwrap_or_default()
    }
    /// What became of one, as of `now`. Whoever asks for it again hears that for a month, as they do at the origin
    /// (framework/host/src/changes.ts); then it goes.
    pub fn settle(&self, id: &str, state: &str, status: u16, answer: &str, now: u64) {
        let over = (state != "held").then_some(now as i64);
        let _ = self.write("UPDATE outbox SET state = ?, status = ?, answer = ?, over = ? WHERE id = ?", params![state, status, answer, over, id]);
        let _ = self.write("DELETE FROM outbox WHERE seq IN (SELECT seq FROM outbox WHERE over < ? ORDER BY over LIMIT 20)", [now.saturating_sub(OVER_MS) as i64]);
    }
    /// What it was given here, but for one thing: whose count of it stands.
    pub fn set_inputs(&self, id: &str, inputs: &str) {
        let _ = self.write("UPDATE outbox SET inputs = ? WHERE id = ?", params![inputs, id]);
    }
    /// Another node has it, and sends it on.
    pub fn with(&self, id: &str) {
        let _ = self.write("UPDATE outbox SET mode = 'with' WHERE id = ?", [id]);
    }
    /// It was sent, and is to be sent again: see `Queued::attempts`.
    pub fn tried(&self, id: &str) {
        let _ = self.write("UPDATE outbox SET attempts = attempts + 1 WHERE id = ?", [id]);
    }

    // ------------------------------------------------------------------ who

    pub fn put_grant(&self, g: &Grant) {
        let _ = self.write(
            "INSERT OR REPLACE INTO grants (scope, token, subject, closed, expires, envelope, headers, pass) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            params![g.scope, g.token, g.subject, g.closed, g.expires as i64, g.envelope, g.headers.to_string(), g.pass.as_ref().and_then(|p| serde_json::to_string(p).ok())],
        );
    }
    fn grants_where(&self, clause: &str, args: &[&str]) -> Vec<Grant> {
        let sql = format!("SELECT scope, token, subject, closed, expires, envelope, headers, pass FROM grants WHERE {clause} ORDER BY expires DESC");
        let Ok(mut q) = self.0.prepare(&sql) else { return Vec::new() };
        let rows = q
            .query_map(rusqlite::params_from_iter(args.iter()), |r| {
                Ok(Grant {
                    scope: r.get(0)?, token: r.get(1)?, subject: r.get(2)?, closed: r.get(3)?, expires: r.get::<_, i64>(4)? as u64, envelope: r.get(5)?,
                    headers: serde_json::from_str(&r.get::<_, String>(6)?).unwrap_or(Value::Null),
                    pass: r.get::<_, Option<String>>(7)?.and_then(|p| serde_json::from_str(&p).ok()),
                })
            })
            .map(|rows| rows.flatten().collect())
            .unwrap_or_default();
        rows
    }
    pub fn grant(&self, scope: &str, token: &str) -> Option<Grant> {
        self.grants_where("scope = ? AND token = ?", &[scope, token]).into_iter().next()
    }
    /// The newest grant that says a session of this scope is this subject's.
    pub fn grant_for(&self, scope: &str, subject: &str) -> Option<Grant> {
        self.grants_where("scope = ? AND subject = ?", &[scope, subject]).into_iter().next()
    }

    /// A read made while the origin could be reached. The newest 150 are kept: they are what the node
    /// asks the origin to let it answer by itself.
    pub fn note_read(&self, scope: &str, path: &str, at: u64) {
        let _ = self.write("INSERT OR REPLACE INTO reads (scope, path, at) VALUES (?, ?, ?)", params![scope, path, at as i64]);
        let _ = self.write("DELETE FROM reads WHERE rowid NOT IN (SELECT rowid FROM reads ORDER BY at DESC LIMIT 150)", []);
    }
    pub fn reads(&self) -> Vec<(String, String)> {
        let Ok(mut q) = self.0.prepare("SELECT scope, path FROM reads ORDER BY at DESC") else { return Vec::new() };
        let rows = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map(|rows| rows.flatten().collect()).unwrap_or_default();
        rows
    }
    /// The session last used in a scope.
    pub fn note_session(&self, scope: &str, headers: &Value, at: u64) {
        let _ = self.write("INSERT OR REPLACE INTO sessions (scope, headers, at) VALUES (?, ?, ?)", params![scope, headers.to_string(), at as i64]);
    }
    /// When a session was last used in a scope here.
    pub fn session_at(&self, scope: &str) -> Option<u64> {
        self.0.query_row("SELECT at FROM sessions WHERE scope = ?", [scope], |r| r.get::<_, i64>(0)).ok().map(|at| at as u64)
    }
    pub fn sessions(&self) -> Vec<(String, Value)> {
        let Ok(mut q) = self.0.prepare("SELECT scope, headers FROM sessions ORDER BY scope") else { return Vec::new() };
        let rows: Vec<(String, String)> = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map(|rows| rows.flatten().collect()).unwrap_or_default();
        rows.into_iter().filter_map(|(scope, headers)| serde_json::from_str(&headers).ok().map(|h| (scope, h))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    static NONE: BTreeSet<String> = BTreeSet::new();

    /// A copy that another node gave says which changes are in it that the origin has not heard of. They are known here for as long as
    /// that copy is what this node has. Those in a record that is settled by merge are, until the origin has heard of them.
    #[test]
    fn which_changes_are_in_a_copy_is_known_for_as_long_as_there_is_that_copy() {
        let db = Db::open(None).unwrap();
        let (line, bell) = ("app/main/line/one", "app/main/bell/one");
        let copy = |n: u64| [(line.to_string(), Some(1), vec![("taken".to_string(), json!(n))])];
        let ids = |name: &str| db.unsent(name).into_values().flat_map(BTreeMap::into_keys).collect::<BTreeSet<_>>();
        let set = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<BTreeSet<_>>();
        let by = |node: &str, ids: &[&str]| Unsent::from([(node.to_string(), ids.iter().map(|id| (id.to_string(), 5)).collect())]);
        db.take_copy(&copy(2), 1, Some(&NONE));
        db.has_now(line, &by("box", &["one", "two"]), true);
        // The third was done here, on top.
        db.state_put(line, "taken", &json!(3)).unwrap();
        db.has_now(line, &by("me", &["three"]), false);
        db.put_doc(bell, Some(1), &Doc::default());
        db.has_now(bell, &by("box", &["one"]), false);
        db.has_now(bell, &by("me", &["one", "three"]), false);
        assert_eq!((ids(line), ids(bell)), (set(&["one", "two", "three"]), set(&["one", "three"])));
        assert_eq!(db.having("one"), BTreeMap::from([line, bell].map(|name| (name.to_string(), "box".to_string()))));
        // (Its turn comes with the next that are asked for, however many were longer ago.)
        assert_eq!(db.kept(Some(0)), [line]);
        // What was done here is done again on the copy that is there.
        db.drop_guesses(&NONE);
        assert_eq!((ids(line), ids(bell)), (set(&["one", "two"]), set(&["one", "three"])));
        // The origin gives its own: nothing is in that one that it does not know.
        db.take_copy(&copy(2), 2, Some(&NONE));
        assert_eq!((ids(line), ids(bell)), (set(&[]), set(&["one", "three"])));
        // Of the other it is told, but for what still waits here: that is sent to it whole.
        let waits = Queued { seq: 0, id: "three".into(), key: None, made_at: 2, subject: None, scope: "main".into(), method: "POST".into(), path: "/turns".into(), headers: json!({}), body: "{}".into(), mode: "run".into(), state: String::new(), status: None, answer: None,
            attempts: 0, inputs: String::new(), presented: String::new(), touched: None, via: None, counted: Counts::new() };
        db.enqueue(&waits).unwrap();
        assert_eq!(db.to_be_heard(6), BTreeMap::from([("one".to_string(), vec![bell.to_string()])]));
        db.heard_of("one", &[bell.to_string()]);
        assert_eq!((ids(bell), db.to_be_heard(6)), (set(&["three"]), BTreeMap::new()));
        // Nobody ever told the origin of this one.
        db.has_now(bell, &by("box", &["never"]), false);
        assert_eq!((db.to_be_heard(5 + OVER_MS).len(), db.to_be_heard(6 + OVER_MS).len()), (1, 0));
        // A record that is no longer this node's to hold takes them with it.
        db.has_now(line, &by("box", &["four"]), true);
        db.forget(&[line.to_string(), bell.to_string()]);
        assert_eq!((ids(line), ids(bell), db.having("four")), (set(&[]), set(&[]), BTreeMap::new()));
    }

    #[test]
    fn a_guess_is_dropped_when_the_origins_copy_is_taken() {
        let db = Db::open(None).unwrap();
        db.take_copy(&[("app/shop/cart/ada".to_string(), Some(1), vec![("lines".to_string(), json!([{ "sku": "tee" }]))])], 1, Some(&NONE));
        assert_eq!(db.holds("app/shop/cart/ada"), Some(Some(1)));
        assert_eq!(db.holds("app/shop/cart/bob"), None);
        assert_eq!(db.state_put("app/shop/cart/ada", "lines", &json!([{ "sku": "tee" }, { "sku": "cap" }])), Ok(true));
        assert_eq!(db.state_put("app/shop/cart/ada", "lines", &json!([{ "sku": "tee" }, { "sku": "cap" }])), Ok(false));
        db.drop_guesses(&NONE);
        assert_eq!(db.state_get("app/shop/cart/ada", "lines").unwrap(), Some(json!([{ "sku": "tee" }])));
    }

    /// With the answer to a change come copies of some records. What was done here to the others since the origin last gave them stays: it may
    /// have been told, and the copy that has it in it is yet to come.
    #[test]
    fn a_copy_of_some_records_leaves_the_others_as_they_were_changed_here() {
        let (db, names) = (Db::open(None).unwrap(), ["app/main/loans/emma", "app/main/loans/o'hara\u{e9}\"", "app/main/loans/jane"]);
        let copy = |name: &str, books: Value| (name.to_string(), Some(1), vec![("books".to_string(), books)]);
        db.take_copy(&names.map(|name| copy(name, json!([]))), 1, Some(&NONE));
        for name in names {
            db.state_put(name, "books", &json!(["guessed"])).unwrap();
        }
        assert!(!db.take_copy(&[copy(names[0], json!(["emma"])), copy(names[1], json!(["persuasion"]))], 2, None));
        assert_eq!(names.map(|name| db.state_get(name, "books").unwrap().unwrap()), [json!(["emma"]), json!(["persuasion"]), json!(["guessed"])]);
        // That one still goes back to what the origin gave, once the origin has said something of all of them.
        db.take_copy(&[], 3, Some(&NONE));
        assert_eq!(names.map(|name| db.state_get(name, "books").unwrap().unwrap()), [json!(["emma"]), json!(["persuasion"]), json!([])]);
        // One that is empty now is held, and has nothing in it.
        assert!(db.take_copy(&[(names[0].to_string(), None, vec![])], 4, None));
        assert_eq!((db.holds(names[0]), db.state_get(names[0], "books").unwrap()), (Some(None), None));
    }

    /// A record that goes at the origin goes here with the next copy: each version of it that was here, and
    /// what the origin signed of it. All that stays is its name, where it may be begun again.
    #[test]
    fn nothing_is_left_of_a_record_that_went() {
        let folder = std::env::temp_dir().join(format!("appd-went-{}", crate::sign::uuid()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("node.db");
        let db = Db::open(file.to_str()).unwrap();
        let left = |word: &str| -> usize {
            let all = std::fs::read_dir(&folder).unwrap().flat_map(|one| std::fs::read(one.unwrap().path()).unwrap()).collect::<Vec<u8>>();
            all.windows(word.len()).filter(|some| *some == word.as_bytes()).count()
        };
        let (gone, refused, stays) = ("app/main/diary/ada", "app/main/letter/ada", "app/main/shelf/a");
        let state = |word: &str, n: usize| vec![("text".to_string(), json!(word.repeat(n)))];
        let signed = |word: &str| Vouched { payload: json!({ "state": word }).to_string(), signature: "s".into() };
        // Each of them was here in several versions, of a few words and of many pages.
        for (at, n) in [400, 3, 90, 1].into_iter().enumerate() {
            db.take_copy(&[(gone.to_string(), Some(1), state("petrichor", n)), (refused.to_string(), Some(1), state("petrichor", n)), (stays.to_string(), Some(1), state("sonder", n))], at as u64, Some(&NONE));
            for name in [gone, refused] {
                db.put_vouched(name, Some(("ada", &signed("petrichor"))));
            }
            db.state_put(gone, "text", &json!("petrichor, guessed")).unwrap();
        }
        assert!(left("petrichor") > 0 && left("sonder") > 0);
        // One is empty at the origin now, and of the other there is no copy for this device.
        let whole = db.whole().unwrap();
        let went = [db.forget(&[refused.to_string()]), db.take_copy(&[(gone.to_string(), None, Vec::new())], 9, Some(&NONE))];
        db.put_vouched(gone, None);
        whole.commit().unwrap();
        db.leave_nothing_beside();
        assert_eq!((went, left("petrichor")), ([true, true], 0));
        assert_eq!((db.holds(gone), db.holds(refused), db.vouched(gone, "ada").is_none()), (Some(None), None, true));
        assert_eq!(db.state_list(stays, ""), Ok(state("sonder", 1)));
        // It is no news the second time.
        assert_eq!([db.forget(&[refused.to_string()]), db.take_copy(&[(gone.to_string(), None, Vec::new())], 10, Some(&NONE))], [false, false]);
        drop(db);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// A phone whose storage is full. What does not fit is not passed over, and nothing of what it belongs
    /// to is stored either, small enough to fit or not: a sale, say, without what was sold.
    #[test]
    fn what_cannot_be_written_leaves_nothing_of_what_it_belongs_to() {
        let (db, one) = (Db::open(None).unwrap(), "app/main/list/one");
        let state = |said: &str| vec![("all".to_string(), json!(said)), ("note".to_string(), json!(said))];
        db.take_copy(&[(one.to_string(), Some(1), state("as it was"))], 1, Some(&NONE));
        let request = |id: &str| Queued { seq: 0, id: id.into(), key: None, made_at: 5, subject: None, scope: "main".into(), method: "POST".into(), path: "/x".into(), headers: json!({}), body: "{}".into(), mode: "run".into(), state: String::new(), status: None, answer: None, attempts: 0, inputs: String::new(), presented: String::new(), touched: None, via: None, counted: Counts::new() };
        // It has room for a little more, and not for much.
        let pages: i64 = db.0.query_row("PRAGMA page_count", [], |r| r.get(0)).unwrap();
        db.0.query_row(&format!("PRAGMA max_page_count = {}", pages + 2), [], |r| r.get::<_, i64>(0)).unwrap();
        let (large, full) = ("x".repeat(100_000), Err("database or disk is full".to_string()));

        let whole = db.whole().unwrap();
        assert_eq!(db.state_put(one, "note", &json!("a little")), Ok(true));
        assert_eq!(db.state_put(one, "all", &json!(large)), full.clone().map(|()| true));
        // What comes after it would fit.
        assert_eq!((db.state_put(one, "note", &json!("a little more")), db.enqueue(&request("a"))), (full.clone().map(|()| true), full.clone()));
        assert_eq!(whole.commit(), full);
        assert_eq!((db.state_list(one, ""), db.outbox(None).len()), (Ok(state("as it was")), 0));

        // The origin's copy of something larger is not taken in part.
        let whole = db.whole().unwrap();
        db.take_copy(&[(one.to_string(), Some(2), vec![("note".to_string(), json!("newer")), ("all".to_string(), json!(large))])], 2, Some(&NONE));
        assert_eq!(whole.commit(), full);
        db.drop_guesses(&NONE);
        assert_eq!((db.state_list(one, ""), db.holds(one)), (Ok(state("as it was")), Some(Some(1))));

        // And what fits is stored, before and after.
        let whole = db.whole().unwrap();
        assert_eq!((db.state_put(one, "note", &json!("a little")), db.enqueue(&request("b"))), (Ok(true), Ok(())));
        assert_eq!(whole.commit(), Ok(()));
        assert_eq!((db.state_get(one, "note"), db.outbox(None).len()), (Ok(Some(json!("a little"))), 1));
        let whole = db.whole().unwrap();
        assert_eq!(db.state_put(one, "note", &json!("not kept")), Ok(true));
        assert_eq!(whole.rollback(), Ok(()));
        assert_eq!(db.state_get(one, "note"), Ok(Some(json!("a little"))));
    }

    /// What an enrolled node asks for does not grow with what the store ever sold.
    #[test]
    fn a_store_asks_for_what_it_wrote_and_a_few_of_the_others_in_turn() {
        let db = Db::open(None).unwrap();
        let (receipt, state) = (|n: usize| format!("app/shop/receipt/{n}"), |said: &str| vec![("receipt".to_string(), json!(said))]);
        db.take_copy(&(0..100).map(|n| (receipt(n), Some(1), state("sold"))).collect::<Vec<_>>(), 1, Some(&NONE));
        assert_eq!(db.kept(None).len(), 100);
        let mut seen = std::collections::BTreeSet::new();
        for turn in 0..10 {
            let asked = db.kept(Some(10));
            assert_eq!(asked.len(), 10);
            db.take_copy(&asked.iter().map(|name| (name.clone(), Some(1), state("sold"))).collect::<Vec<_>>(), 2 + turn, Some(&NONE));
            seen.extend(asked);
        }
        assert_eq!(seen.len(), 100, "each of them had its turn");
        // One is written here, and one begins here: both are asked for at once, whoever's turn it is.
        db.state_put(&receipt(99), "receipt", &json!("returned")).unwrap();
        db.begin(&receipt(100));
        db.state_put(&receipt(100), "receipt", &json!("sold here")).unwrap();
        let asked = db.kept(Some(0));
        assert_eq!(asked, vec![receipt(100), receipt(99)]);
        // The origin knows of the return and has not heard of the other. Nobody asked for the rest.
        db.take_copy(&[(receipt(99), Some(1), state("returned"))], 20, Some(&NONE));
        assert_eq!(db.state_get(&receipt(99), "receipt").unwrap(), Some(json!("returned")));
        assert!(db.holds(&receipt(100)).is_none());
        assert_eq!(db.state_get(&receipt(5), "receipt").unwrap(), Some(json!("sold")));
        assert!(db.kept(Some(0)).is_empty());
    }

    /// With no connection the origin's last yes counts, and not for ever.
    #[test]
    fn what_the_origin_said_held_is_good_until_its_word_runs_out() {
        let db = Db::open(None).unwrap();
        let envelope = json!({ "payload": json!({ "holds": ["main/cap:may-count"] }).to_string() }).to_string();
        db.put_grant(&Grant { scope: "main".into(), token: "t".into(), subject: Some("robin".into()), closed: false, expires: 1_000, envelope, headers: json!({}), pass: None });
        let word = db.grant("main", "t").unwrap();
        assert_eq!(word.holds(999), vec!["main/cap:may-count".to_string()]);
        assert!(word.holds(1_000).is_empty());
        assert!(db.grant("main", "someone else").is_none());
    }

    /// A device that is removed keeps nothing it was given. That it was removed, and what was done
    /// on it and not sent yet, it does not forget, however often it is started again.
    #[test]
    fn a_removed_device_lets_go_of_everything_but_that_and_what_waits() {
        let db = Db::open(None).unwrap();
        db.take_copy(&[("app/main/tally/x".to_string(), Some(1), vec![("count".to_string(), json!(3))])], 1, Some(&NONE));
        db.put_artifact("d", "{}", b"code");
        db.note_session("main", &json!({ "authorization": "Bearer secret" }), 1);
        db.put_grant(&Grant { scope: "main".into(), token: "t".into(), subject: None, closed: false, expires: 9, envelope: "{}".into(), headers: json!({}), pass: None });
        for (key, value) in [("snapshot", "{}"), ("generation", "4"), ("origin-key", "k"), ("removed", "7")] {
            db.set_meta(key, value);
        }
        for (id, state) in [("waits", "pending"), ("done", "applied")] {
            db.enqueue(&Queued { seq: 0, id: id.into(), key: None, made_at: 5, subject: None, scope: "main".into(), method: "POST".into(), path: "/x".into(), headers: json!({}), body: "{}".into(), mode: "run".into(), state: String::new(), status: None, answer: None, attempts: 0, inputs: String::new(), presented: String::new(), touched: None, via: None, counted: Counts::new() }).unwrap();
            if state == "applied" {
                db.settle(id, state, 201, "{}", 9);
            }
        }
        db.let_go().unwrap();
        assert!(db.holds("app/main/tally/x").is_none() && db.digests().is_empty() && db.sessions().is_empty() && db.grant("main", "t").is_none());
        assert_eq!([db.meta("snapshot"), db.meta("generation"), db.meta("origin-key"), db.meta("removed")], [None, None, Some("k".into()), Some("7".into())]);
        assert_eq!(db.outbox(None).iter().map(|q| q.id.as_str()).collect::<Vec<_>>(), vec!["waits"]);
        db.let_go_of_outbox().unwrap();
        assert!(db.outbox(None).is_empty());
    }

    #[test]
    fn whoever_leaves_leaves_no_word_of_theirs_in_the_file() {
        let at = std::env::temp_dir().join(format!("appd-left-{}.db", crate::sign::uuid()));
        let file = at.to_str().unwrap();
        let db = Db::open(Some(file)).unwrap();
        db.put_artifact("d", "{}", b"code");
        db.take_copy(&[("app/main/loans/emma-7".to_string(), Some(1), vec![("reader".to_string(), json!("emma-7"))])], 1, Some(&NONE));
        db.note_session("main", &json!({ "authorization": "Bearer emma-7" }), 1);
        db.put_grant(&Grant { scope: "main".into(), token: "emma-7".into(), subject: Some("emma-7".into()), closed: false, expires: 9, envelope: "{}".into(), headers: json!({}), pass: None });
        let holds = || std::fs::read(&at).unwrap().windows(6).any(|some| some == b"emma-7");
        db.leave_nothing_beside();
        assert!(holds());
        db.forget_sessions();
        db.let_go_of_whoever().unwrap();
        assert!(!holds());
        assert_eq!(db.digests(), ["d"], "what runs here is the application's, and stays");
        drop(db);
        for beside in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{file}{beside}"));
        }
    }

    #[test]
    fn a_number_is_handed_out_once_and_blocks_are_used_in_order() {
        let db = Db::open(None).unwrap();
        assert_eq!(db.draw("shop/sequence:orders"), None);
        db.add_block("shop/sequence:orders", 41, 43);
        db.add_block("shop/sequence:orders", 90, 91);
        assert_eq!(db.numbers_left("shop/sequence:orders"), 3);
        assert_eq!([db.draw("shop/sequence:orders"), db.draw("shop/sequence:orders"), db.draw("shop/sequence:orders"), db.draw("shop/sequence:orders")], [Some(41), Some(42), Some(90), None]);
        assert_eq!(db.draw("shop/sequence:receipts"), None);
    }

    #[test]
    fn a_record_settled_by_merge_is_not_dropped_with_the_guesses() {
        let db = Db::open(None).unwrap();
        let policies = std::collections::BTreeMap::from([("onHand".to_string(), "counter".to_string())]);
        let doc = merge::absorb(&Doc::default(), &policies, &[("onHand".to_string(), json!(7))].into_iter().collect(), "node", 1);
        db.put_doc("app/shop/stock/tee", Some(1), &doc);
        db.show("app/shop/stock/tee", Some(1), &doc);
        db.take_copy(&[("app/shop/cart/ada".to_string(), Some(1), vec![])], 1, Some(&NONE));
        assert_eq!(db.state_get("app/shop/stock/tee", "onHand").unwrap(), Some(json!(7)));
        assert_eq!(db.holds("app/shop/stock/tee"), Some(Some(1)));
    }

    #[test]
    fn what_is_carried_for_another_node_is_kept_once_and_handed_back_once() {
        let db = Db::open(None).unwrap();
        db.carry("phone", "t1", "sealed-1");
        db.carry("phone", "t1", "sealed-1-again");
        db.carry("phone", "t2", "sealed-2");
        let waiting = db.to_forward(0);
        assert_eq!(waiting.iter().map(|(_, s)| s.as_str()).collect::<Vec<_>>(), vec!["sealed-1", "sealed-2"]);
        db.forwarded(waiting[0].0, Some("outcome-1"));
        db.forwarded(waiting[1].0, None);
        assert_eq!(db.hand_back("phone"), vec!["outcome-1".to_string()]);
        assert!(db.hand_back("phone").is_empty());
        assert_eq!(db.carrying(None), 0);
    }

    #[test]
    fn what_is_handed_over_is_said_in_parts() {
        let of = |sizes: &[usize]| at_once(&sizes.iter().map(|size| json!({ "sealed": "x".repeat(*size) })).collect::<Vec<_>>()).iter().map(|part| part.len()).collect::<Vec<_>>();
        assert_eq!(of(&[]), Vec::<usize>::new());
        assert_eq!(of(&[1, 1, 1]), vec![3]);
        assert_eq!(of(&[CARRIED_BYTES; 20]), vec![8, 8, 4]);
        // One that is larger than all of it goes by itself.
        assert_eq!(of(&[1, 2 * AT_ONCE_BYTES, 1, AT_ONCE_BYTES - 1, 1]), vec![1, 1, 2, 1]);
    }

    #[test]
    fn what_is_carried_for_others_has_an_end_however_many_they_are() {
        let db = Db::open(None).unwrap();
        assert!(!db.carry("phone", "large", &"x".repeat(CARRIED_BYTES + 1)));
        for one in 0..CARRIED_IN_ALL {
            assert!(db.carry(&format!("phone-{}", one / CARRIED), &format!("t{one}"), "sealed"));
        }
        assert!(!db.carry("phone-0", "one more", "sealed"));
        assert!(!db.carry("another", "t", "sealed"));
        // There is room again for one, once it is known what became of one, and nobody came for that.
        db.forwarded(db.to_forward(0)[0].0, Some("outcome"));
        assert!(db.carry("another", "t", "sealed"));
        assert!(!db.carry("another", "one more", "sealed"));
        assert!(db.hand_back("phone-0").is_empty());
        // Nor is there room for as much as they like of what is large.
        let db = Db::open(None).unwrap();
        let took = (0..CARRIED_IN_ALL).filter(|one| db.carry(&format!("phone-{one}"), "t", &"x".repeat(CARRIED_BYTES))).count();
        assert_eq!(took, CARRIED_BYTES_IN_ALL / CARRIED_BYTES);
    }

    #[test]
    fn what_is_carried_is_handed_on_as_much_as_goes_at_once_and_never_nothing() {
        let db = Db::open(None).unwrap();
        for one in 0..20 {
            assert!(db.carry("phone", &format!("t{one}"), &"x".repeat(CARRIED_BYTES)));
        }
        // It is said in parts, and each once, whether or not what became of it could be kept.
        let (mut last, mut said) = (0, 0);
        while let Some((row, _)) = db.to_forward(last).last() {
            assert!(db.to_forward(last).len() <= AT_ONCE_BYTES / CARRIED_BYTES);
            said += db.to_forward(last).len();
            last = *row;
        }
        assert_eq!(said, 20);
    }

    #[test]
    fn the_outbox_keeps_its_order_and_what_became_of_each_request() {
        let db = Db::open(None).unwrap();
        for id in ["a", "b"] {
            db.enqueue(&Queued { seq: 0, id: id.into(), key: None, made_at: 5, subject: Some("ada".into()), scope: "shop".into(), method: "POST".into(), path: "/x".into(), headers: json!({}), body: "{}".into(), mode: "run".into(), state: String::new(), status: None, answer: None, attempts: 0, inputs: String::new(), presented: "shown".into(), touched: None, via: None, counted: Counts::new() }).unwrap();
        }
        assert_eq!([db.ahead(false), db.ahead(true), db.owes(0), db.owes(1), db.owes(2)], [true, true, true, true, false]);
        db.settle("a", "applied", 201, "{}", 9);
        assert_eq!(db.outbox(Some("pending")).iter().map(|q| q.id.as_str()).collect::<Vec<_>>(), vec!["b"]);
        // Nobody can say what became of the other: it still waits, however often it is sent. Only, nobody waits for it in the end.
        for _ in 1..TRIES {
            db.tried("b");
        }
        assert_eq!([db.ahead(false), db.ahead(true), db.owes(0)], [true; 3]);
        db.tried("b");
        assert_eq!([db.ahead(false), db.ahead(true), db.owes(0)], [false, false, true]);
        db.settle("b", "refused", 500, "{}", 9);
        assert!(!db.owes(0));
        assert_eq!(db.outbox(None).len(), 2);
        assert_eq!(db.outbox(None)[1].presented, "shown");
    }

    #[test]
    fn what_became_of_a_request_is_remembered_for_a_month_and_what_waits_until_it_no_longer_does() {
        let db = Db::open(None).unwrap();
        for id in ["done", "next", "waits", "held"] {
            db.enqueue(&Queued { seq: 0, id: id.into(), key: None, made_at: 5, subject: None, scope: "main".into(), method: "POST".into(), path: "/x".into(), headers: json!({}), body: "{}".into(), mode: "run".into(), state: String::new(), status: None, answer: None, attempts: 0, inputs: String::new(), presented: String::new(), touched: None, via: None, counted: Counts::new() }).unwrap();
        }
        let ids = |of: Vec<Queued>| of.into_iter().map(|q| q.id).collect::<Vec<_>>();
        db.settle("done", "applied", 201, "{}", 1_000);
        db.settle("held", "held", 401, "{}", 1_000);
        db.settle("next", "refused", 409, "{}", 1_000 + OVER_MS);
        assert_eq!((db.became("done"), db.request("done").is_some()), (Some((201, "{}".into())), true));
        assert_eq!(db.states(false), [("applied", 1), ("held", 1), ("pending", 1), ("refused", 1)].map(|(state, n)| (state.to_string(), n)).into());
        // Another is over, a little later: then the first of them goes.
        db.settle("next", "refused", 409, "{}", 1_001 + OVER_MS);
        assert_eq!((ids(db.outbox(None)), ids(db.waiting())), (vec!["next".into(), "waits".into(), "held".into()], vec!["waits".into(), "held".into()]));
        assert_eq!(db.became("done"), None);
    }

    #[test]
    fn a_copy_someone_showed_is_held_until_the_origin_is_asked() {
        let db = Db::open(None).unwrap();
        let (name, state) = ("app/shop/order/HW-1", |status: &str| vec![("order".to_string(), json!({ "status": status }))]);
        db.take_shown(name, Some(1), &state("shown"), 10, 0);
        assert_eq!(db.state_get(name, "order").unwrap(), Some(json!({ "status": "shown" })));
        // Something was done to it here: another copy does not undo that.
        db.state_put(name, "order", &json!({ "status": "returned" })).unwrap();
        db.take_shown(name, Some(1), &state("shown again"), 20, 0);
        assert_eq!(db.state_get(name, "order").unwrap(), Some(json!({ "status": "returned" })));
        // It was lent: the origin is not asked for it, and it is gone once the origin is asked.
        assert!(db.kept(None).is_empty());
        db.take_copy(&[], 5, Some(&NONE));
        assert!(db.holds(name).is_none());
        db.take_shown(name, Some(1), &state("shown"), 10, 0);
        // The origin's own copy replaces it, and only a newer one that was shown replaces that.
        db.take_copy(&[(name.to_string(), Some(1), state("origin"))], 30, Some(&NONE));
        db.take_shown(name, Some(1), &state("older"), 25, 30);
        assert_eq!(db.state_get(name, "order").unwrap(), Some(json!({ "status": "origin" })));
        db.take_shown(name, Some(1), &state("newer"), 35, 30);
        assert_eq!(db.state_get(name, "order").unwrap(), Some(json!({ "status": "newer" })));
        // What the origin gave this node itself is its own to ask for again.
        assert_eq!(db.kept(None), vec![name.to_string()]);
        db.drop_guesses(&NONE);
        assert_eq!(db.state_get(name, "order").unwrap(), Some(json!({ "status": "origin" })));
    }

    #[test]
    fn a_consent_is_used_once_and_what_it_said_is_let_go_of() {
        let db = Db::open(None).unwrap();
        for id in ["used", "unused"] {
            db.put_seen(&Seen { id: id.into(), device: "phone".into(), text: "who they are".into(), at: 5, request: None, slip: None });
        }
        db.use_seen("used", "r1");
        db.use_seen("used", "r2");
        db.give_slip("used", "code");
        // The same id again, from another device: the first stays.
        db.put_seen(&Seen { id: "used".into(), device: "thief".into(), text: "x".into(), at: 6, request: None, slip: None });
        let kept = db.seen("used").unwrap();
        assert_eq!((kept.device.as_str(), kept.request.as_deref(), kept.slip.as_deref()), ("phone", Some("r1"), Some("code")));
        db.forget_seen(10);
        assert!(db.seen("unused").is_none());
        let kept = db.seen("used").unwrap();
        assert_eq!((kept.text.as_str(), kept.request.as_deref(), kept.slip), ("", Some("r1"), None));
    }

    /// What is owed after a change is there again after a restart, the longest due first, and goes with the record it is about.
    #[test]
    fn what_is_owed_after_a_change_is_kept_with_the_record() {
        let db = Db::open(None).unwrap();
        for (name, at) in [("app/main/loan/one", 20), ("app/main/loan/two", 10), ("app/main/loan/three", 30)] {
            db.owe(name, Some(&Owed::new(1, at)));
        }
        assert_eq!((db.due(9, &[]), db.due(20, &[]).as_deref()), (None, Some("app/main/loan/two")));
        db.owe("app/main/loan/two", Some(&Owed { at: None, ..Owed::new(1, 10) }));
        assert_eq!((db.owed("app/main/loan/two"), db.due(25, &[]).as_deref()), (None, Some("app/main/loan/one")));
        // With the change it was noted for, or not at all.
        let whole = db.whole().unwrap();
        db.owe("app/main/loan/one", None);
        drop(whole);
        assert_eq!(db.owed("app/main/loan/one"), Some(Owed::new(1, 20)));
        assert!(db.forget(&["app/main/loan/one".into()]));
        assert_eq!(db.due(99, &[]).as_deref(), Some("app/main/loan/three"));
    }
}
