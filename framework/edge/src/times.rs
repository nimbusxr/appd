//! How long answers took that this node gave by itself (ADR 82).
//!
//! Whoever answers a request measures it. While the origin answers, it does; what an enrolled
//! node answers without it is measured here, added up by the minute, and handed over when the
//! origin is there again, for the minutes in which it happened. Somebody's own device measures
//! nothing: nobody could tell what it says from what it makes up.
//!
//! What is handed over at once has a name, this program's and a number, and is kept until the
//! origin has said that it took it: sent again, it is known by that. What was not written down
//! yet when this program ends without warning is lost, ten seconds at most.
use crate::node::Node;
use crate::runtime::now_ms;
use crate::store::Db;
use appd_core::counts::Counted;
use appd_core::times::{self, Measured, Row};
use rusqlite::params;
use serde_json::json;
use crate::os::Instant;
use std::time::Duration;

/// Which component served a request, and the address as its manifest writes it.
pub(crate) type Served = Option<(Counted, String)>;

/// How often what was measured is written down.
const KEEP: Duration = Duration::from_secs(10);
/// How much is handed over each time this node catches up: the rest goes the next time.
const AT_ONCE: usize = 5;

/// What was measured here and not handed over.
pub(crate) struct Measuring { since: Instant, all: Vec<Measured>, handed: u64 }
impl Default for Measuring {
    fn default() -> Measuring {
        Measuring { since: Instant::now(), all: Vec::new(), handed: 0 }
    }
}

impl Node {
    /// This node answered a request by itself, which somebody waited for since `began`.
    pub(crate) fn measured(&self, served: Served, status: u16, began: Instant) {
        let Some((counted, address)) = served.filter(|_| self.config.enrolled()) else { return };
        let ms = began.elapsed().as_millis() as u64;
        self.measuring.lock().unwrap().all.push(Measured { at: now_ms(), counted, address, place: times::NODES.into(), status, ms, late: false });
    }

    /// Write down what was measured since the last time, now and then.
    pub(crate) fn keep_times(&self, now: bool) {
        let all = {
            let mut mine = self.measuring.lock().unwrap();
            if !now && mine.since.elapsed() < KEEP {
                return;
            }
            mine.since = Instant::now();
            std::mem::take(&mut mine.all)
        };
        if let Err(e) = self.db.lock().add_times(&times::gathered(&[], &all), now_ms()) {
            crate::os::say(&format!("how long answers took could not be written down: {e}"));
        }
    }

    /// Hand it over to the origin, which is there.
    pub(crate) fn hand_over(&self) -> Result<(), String> {
        self.keep_times(true);
        for _ in 0..AT_ONCE {
            let name = {
                let mut mine = self.measuring.lock().unwrap();
                mine.handed += 1;
                format!("{} {}", self.since, mine.handed)
            };
            let Some((batch, rows)) = self.db.lock().times_to_hand_over(&name).map_err(|e| e.to_string())? else { return Ok(()) };
            let (who, n) = batch.split_once(' ').unwrap_or((&batch, "0"));
            let body = json!({ "as": who, "n": n.parse::<u64>().unwrap_or(0), "rows": rows }).to_string();
            let said = self.asks(&format!("/{}/_edge/times", self.config.app), &body, crate::waits::WAITS)?;
            // Taken; or not wanted, now or later. Anything else is no answer to it.
            if !matches!(said.status, 200 | 400 | 403 | 404) {
                return Ok(());
            }
            self.db.lock().times_handed_over(&batch);
        }
        Ok(())
    }
}

impl Db {
    /// Add rows to those not handed over yet. What is hours ago is kept by the hour from then on,
    /// and what the origin would not take any more is gone.
    fn add_times(&self, rows: &[Row], now: u64) -> rusqlite::Result<()> {
        let all = self.0.unchecked_transaction()?;
        let old = self.rows("SELECT row FROM times WHERE batch = '' AND span = 1 AND minute < ?", params![times::since(1, now) as i64])?;
        all.execute("DELETE FROM times WHERE batch = '' AND span = 1 AND minute < ?", [times::since(1, now) as i64])?;
        all.execute("DELETE FROM times WHERE minute < ?", [(now.saturating_sub(times::NODE_MS) / 60_000) as i64])?;
        for row in times::settled(&[old, rows.to_vec()].concat(), now) {
            let key = json!([row.span, row.minute, row.by, row.version, row.split, row.arm, row.place]).to_string();
            let had = self.rows("SELECT row FROM times WHERE batch = '' AND key = ?", params![key])?;
            for row in times::gathered(&[had, vec![row]].concat(), &[]) {
                all.execute("INSERT OR REPLACE INTO times (batch, key, span, minute, row) VALUES ('', ?, ?, ?, ?)", params![key, row.span as i64, row.minute as i64, json!(row).to_string()])?;
            }
        }
        all.commit()
    }
    /// What is to be handed over next, and under which name: what was sent and not taken, as far
    /// as this node knows, or else what there is, under a new one.
    fn times_to_hand_over(&self, name: &str) -> rusqlite::Result<Option<(String, Vec<Row>)>> {
        let sent = |db: &Db| db.0.query_row("SELECT batch FROM times WHERE batch != '' LIMIT 1", [], |r| r.get::<_, String>(0)).map(Some).or_else(|e| if e == rusqlite::Error::QueryReturnedNoRows { Ok(None) } else { Err(e) });
        if sent(self)?.is_none() {
            self.0.execute("UPDATE times SET batch = ? WHERE batch = '' AND key IN (SELECT key FROM times WHERE batch = '' ORDER BY minute LIMIT ?)", params![name, times::AT_ONCE as i64])?;
        }
        Ok(match sent(self)? {
            Some(batch) => { let rows = self.rows("SELECT row FROM times WHERE batch = ?", params![batch])?; Some((batch, rows)) }
            None => None,
        })
    }
    fn times_handed_over(&self, batch: &str) {
        let _ = self.0.execute("DELETE FROM times WHERE batch = ?", [batch]);
    }
    fn rows(&self, sql: &str, with: &[&dyn rusqlite::ToSql]) -> rusqlite::Result<Vec<Row>> {
        let mut found = self.0.prepare_cached(sql)?;
        let rows = found.query_map(with, |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows.iter().filter_map(|row| serde_json::from_str(row).ok()).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    const NOW: u64 = 1_800_000_000_000;
    fn at(at: u64) -> Vec<Row> {
        times::gathered(&[], &[Measured { at, counted: Counted { by: "main/board".into(), version: "1.0.0".into(), arms: BTreeMap::new() }, address: "GET /board".into(), place: times::NODES.into(), status: 200, ms: 5, late: false }])
    }
    fn total(rows: &[Row]) -> u64 {
        rows.iter().flat_map(|row| row.what.values()).flat_map(|fell| &fell.answered).sum()
    }

    #[test]
    fn what_was_sent_is_sent_again_as_it_was_until_it_is_taken_and_what_came_since_goes_after_it() {
        let db = Db::open(None).unwrap();
        assert!(db.times_to_hand_over("a 1").unwrap().is_none());
        db.add_times(&at(NOW), NOW).unwrap();
        db.add_times(&at(NOW), NOW).unwrap();
        let (first, rows) = db.times_to_hand_over("a 2").unwrap().unwrap();
        assert_eq!((first.as_str(), rows.len(), total(&rows)), ("a 2", 1, 2));
        db.add_times(&at(NOW), NOW).unwrap();
        assert_eq!(db.times_to_hand_over("a 3").unwrap().unwrap(), (first.clone(), rows), "nobody said that it was taken");
        db.times_handed_over(&first);
        let (second, rows) = db.times_to_hand_over("a 4").unwrap().unwrap();
        assert_eq!((second.as_str(), total(&rows)), ("a 4", 1));
        db.times_handed_over(&second);
        assert!(db.times_to_hand_over("a 5").unwrap().is_none());
    }

    #[test]
    fn a_node_that_is_away_for_long_keeps_little_and_nothing_nobody_wants() {
        let db = Db::open(None).unwrap();
        for minute in 0..120 {
            db.add_times(&at(NOW + minute * 60_000), NOW + minute * 60_000).unwrap();
        }
        let day = 24 * 3_600_000;
        db.add_times(&[], NOW + day).unwrap();
        let (_, rows) = db.times_to_hand_over("a 1").unwrap().unwrap();
        assert_eq!((rows.len(), total(&rows)), (2, 120), "by the hour");
        db.add_times(&[], NOW + 40 * day).unwrap();
        assert!(db.times_to_hand_over("a 2").unwrap().is_none());
    }
}
