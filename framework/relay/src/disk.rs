//! What a follower keeps, on its disk: one log for all objects, in files that are deleted whole
//! once nothing in them is needed. Whoever waits for something to be safe shares one flush with
//! everybody who waits at that moment.
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use tokio::sync::watch;

/// Where some bytes are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct At {
    pub file: u64,
    pub offset: u64,
    pub len: u32,
}

/// A line of the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line<'a> {
    /// `there`: how far each region's bucket was when it came.
    Take { object: &'a str, session: u64, from: u32, to: u32, there: There, at: u64, body: &'a [u8] },
    /// What a session starts from; `whole` is false if that is nothing.
    Begin { object: &'a str, session: u64, frame: u32, there: There, at: u64, whole: bool, body: &'a [u8] },
    Seal { object: &'a str, epoch: u64, at: u64 },
    Home { term: u64, region: usize },
    /// When the object is to be woken, and its name. Never: 0.
    Alarm { object: &'a str, wake: u64, name: &'a str },
}

/// How far the buckets are, of as many regions as there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct There {
    regions: u8,
    to: [Option<u32>; 2],
}

impl There {
    pub fn new(there: &[Option<u32>]) -> Self {
        let mut to = [None; 2];
        for (to, there) in to.iter_mut().zip(there) {
            *to = *there;
        }
        Self { regions: there.len().min(2) as u8, to }
    }

    pub fn regions(&self) -> &[Option<u32>] {
        &self.to[..usize::from(self.regions.min(2))]
    }

    fn write(&self, out: &mut Vec<u8>) {
        out.push(self.regions);
        for to in self.to {
            out.extend(to.unwrap_or(u32::MAX).to_le_bytes());
        }
    }

    /// 9 bytes of `b`, from `i` on.
    fn read(b: &[u8], i: usize) -> Option<Self> {
        let to = |i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?)).map(|n| Some(n).filter(|&n| n != u32::MAX));
        Some(Self { regions: *b.get(i)?, to: [to(i + 1)?, to(i + 5)?] })
    }
}

impl Line<'_> {
    /// How many bytes at its end are an object's.
    fn body(&self) -> u32 {
        match self {
            Line::Take { body, .. } | Line::Begin { body, .. } => body.len() as u32,
            Line::Seal { .. } | Line::Home { .. } | Line::Alarm { .. } => 0,
        }
    }
}

/// Its length and its checksum.
const HEAD: usize = 8;

impl Line<'_> {
    fn write(&self, out: &mut Vec<u8>) {
        let start = out.len();
        out.extend([0; HEAD]);
        let name = |out: &mut Vec<u8>, kind: u8, object: &str| {
            out.push(kind);
            out.extend((object.len() as u16).to_le_bytes());
            out.extend(object.as_bytes());
        };
        match *self {
            Line::Take { object, session, from, to, there, at, body } => {
                name(out, 1, object);
                out.extend(session.to_le_bytes());
                out.extend(from.to_le_bytes());
                out.extend(to.to_le_bytes());
                there.write(out);
                out.extend(at.to_le_bytes());
                out.extend(body);
            }
            Line::Begin { object, session, frame, there, at, whole, body } => {
                name(out, 3, object);
                out.extend(session.to_le_bytes());
                out.extend(frame.to_le_bytes());
                there.write(out);
                out.extend(at.to_le_bytes());
                out.push(whole.into());
                out.extend(body);
            }
            Line::Home { term, region } => {
                name(out, 4, "");
                out.extend(term.to_le_bytes());
                out.extend((region as u64).to_le_bytes());
            }
            Line::Alarm { object, wake, name: named } => {
                name(out, 5, object);
                out.extend(wake.to_le_bytes());
                out.extend(named.as_bytes());
            }
            Line::Seal { object, epoch, at } => {
                name(out, 2, object);
                out.extend(epoch.to_le_bytes());
                out.extend(at.to_le_bytes());
            }
        }
        let payload = &out[start + HEAD..];
        let (len, sum) = (payload.len() as u32, crc32fast::hash(payload));
        out[start..start + 4].copy_from_slice(&len.to_le_bytes());
        out[start + 4..start + HEAD].copy_from_slice(&sum.to_le_bytes());
    }

    /// The line `payload` is, if it is one.
    fn read(payload: &[u8]) -> Option<Line<'_>> {
        let (&kind, rest) = payload.split_first()?;
        let (len, rest) = rest.split_first_chunk::<2>()?;
        let (object, rest) = rest.split_at_checked(u16::from_le_bytes(*len).into())?;
        let object = std::str::from_utf8(object).ok()?;
        let long = |b: &[u8], i: usize| Some(u64::from_le_bytes(b.get(i..i + 8)?.try_into().ok()?));
        let short = |b: &[u8], i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?));
        match kind {
            1 => Some(Line::Take { object, session: long(rest, 0)?, from: short(rest, 8)?, to: short(rest, 12)?, there: There::read(rest, 16)?, at: long(rest, 25)?, body: rest.get(33..)? }),
            3 => Some(Line::Begin { object, session: long(rest, 0)?, frame: short(rest, 8)?, there: There::read(rest, 12)?, at: long(rest, 21)?, whole: *rest.get(29)? == 1, body: rest.get(30..)? }),
            4 => Some(Line::Home { term: long(rest, 0)?, region: usize::try_from(long(rest, 8)?).ok()? }),
            5 => Some(Line::Alarm { object, wake: long(rest, 0)?, name: std::str::from_utf8(rest.get(8..)?).ok()? }),
            2 => Some(Line::Seal { object, epoch: long(rest, 0)?, at: long(rest, 8)? }),
            _ => None,
        }
    }
}

struct Written {
    /// Not yet with the writer, by the file it goes to.
    waiting: Vec<(u64, Vec<u8>)>,
    file: u64,
    offset: u64,
    /// When the first line went to `file` that was not there before.
    since: Option<Instant>,
    /// Lines ever given to this log: what a flush is waited for by.
    lines: u64,
    closing: bool,
}

pub struct Disk {
    dir: PathBuf,
    written: Mutex<Written>,
    wake: Condvar,
    safe: watch::Sender<u64>,
    /// Whoever writes, until the log is closed.
    writer: Mutex<Option<JoinHandle<()>>>,
}

fn name(file: u64) -> String {
    format!("{file:016x}.log")
}

fn files(dir: &Path) -> io::Result<BTreeSet<u64>> {
    let mut found = BTreeSet::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?.file_name();
        if let Some(n) = entry.to_str().and_then(|n| n.strip_suffix(".log")).and_then(|n| u64::from_str_radix(n, 16).ok()) {
            found.insert(n);
        }
    }
    Ok(found)
}

/// The whole lines at the start of `bytes`, each given to `line`. How much of it they are.
fn lines(bytes: &[u8], mut line: impl FnMut(Line<'_>, u64)) -> usize {
    let mut at = 0;
    while let Some(head) = bytes[at..].first_chunk::<HEAD>() {
        let len = u32::from_le_bytes([head[0], head[1], head[2], head[3]]) as usize;
        let sum = u32::from_le_bytes([head[4], head[5], head[6], head[7]]);
        let Some(payload) = bytes[at + HEAD..].get(..len).filter(|p| crc32fast::hash(p) == sum) else { break };
        let Some(read) = Line::read(payload) else { break };
        let end = at + HEAD + len;
        line(read, end as u64);
        at = end;
    }
    at
}

impl Disk {
    /// Open the log in `dir`, giving `line` each line that is in it and where its bytes are, and who
    /// this follower is: a name made with the directory. One whose directory was lost is another
    /// follower, not this one knowing nothing.
    pub fn open(dir: &Path, mut line: impl FnMut(Line<'_>, At)) -> io::Result<(Arc<Self>, String)> {
        fs::create_dir_all(dir)?;
        let found = files(dir)?;
        let who = match fs::read_to_string(dir.join("id")) {
            Ok(id) if !id.is_empty() => id,
            _ if !found.is_empty() => return Err(io::Error::other("there is a log here and no id: this follower cannot say who it is")),
            _ => {
                let mut random = [0; 8];
                getrandom::fill(&mut random).map_err(|e| io::Error::other(e.to_string()))?;
                let id: String = random.iter().map(|b| format!("{b:02x}")).collect();
                let tmp = dir.join("id.tmp");
                let mut file = File::create(&tmp)?;
                file.write_all(id.as_bytes())?;
                file.sync_all()?;
                fs::rename(&tmp, dir.join("id"))?;
                File::open(dir)?.sync_all()?;
                id
            }
        };
        let newest = found.last().copied();
        for &n in &found {
            let path = dir.join(name(n));
            let mut bytes = Vec::new();
            File::open(&path)?.read_to_end(&mut bytes)?;
            let whole = lines(&bytes, |read, end| {
                let len = read.body();
                line(read, At { file: n, offset: end - u64::from(len), len });
            });
            if whole < bytes.len() {
                // The last thing written before a crash: nobody was told that it is here.
                if Some(n) != newest {
                    return Err(io::Error::other(format!("{} does not read from {whole} on: delete the directory, and this is a new follower", path.display())));
                }
                let file = File::options().write(true).open(&path)?;
                file.set_len(whole as u64)?;
                file.sync_all()?;
            }
        }
        let file = newest.map_or(0, |n| n + 1);
        let disk = Arc::new(Self {
            dir: dir.to_owned(),
            written: Mutex::new(Written { waiting: Vec::new(), file, offset: 0, since: None, lines: 0, closing: false }),
            wake: Condvar::new(),
            safe: watch::Sender::new(0),
            writer: Mutex::new(None),
        });
        let this = Arc::clone(&disk);
        let writer = std::thread::Builder::new().name("disk".into()).spawn(move || {
            if let Err(e) = this.run() {
                // What was written may or may not be there. Nobody was told that it is.
                eprintln!("[relay] the disk failed: {e}");
                std::process::exit(1);
            }
        })?;
        *disk.writer.lock().unwrap_or_else(|e| e.into_inner()) = Some(writer);
        Ok((disk, who))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Written> {
        self.written.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Give the log a line. Where its bytes will be; `safe` says when they are.
    pub fn add(&self, line: &Line<'_>) -> At {
        self.lock().since.get_or_insert_with(Instant::now);
        self.carry(line)
    }

    /// The same for one that an earlier file has, and that has to stay known when that goes.
    pub fn carry(&self, line: &Line<'_>) -> At {
        let mut w = self.lock();
        let file = w.file;
        if w.waiting.last().is_none_or(|(f, _)| *f != file) {
            w.waiting.push((file, Vec::new()));
        }
        let Some((_, buffer)) = w.waiting.last_mut() else { unreachable!("one was just put there") };
        let before = buffer.len();
        line.write(buffer);
        let len = line.body();
        w.offset += (w.waiting.last().map_or(0, |(_, b)| b.len()) - before) as u64;
        w.lines += 1;
        let at = At { file, offset: w.offset - u64::from(len), len };
        drop(w);
        self.wake.notify_one();
        at
    }

    /// Waits until everything given so far is on the disk.
    pub async fn safe(&self) {
        let upto = self.lock().lines;
        let _ = self.safe.subscribe().wait_for(|&safe| safe >= upto).await;
    }

    /// How much the file that is written to has.
    pub fn size(&self) -> u64 {
        self.lock().offset
    }

    /// For how long it has been written to, if it has.
    pub fn age(&self) -> Option<Duration> {
        self.lock().since.map(|since| since.elapsed())
    }

    /// Write to a new file from here on: those before it can go once nothing in them is needed.
    pub fn turn(&self) {
        let mut w = self.lock();
        w.file += 1;
        (w.offset, w.since) = (0, None);
    }

    /// The file that is written to.
    pub fn file(&self) -> u64 {
        self.lock().file
    }

    /// Delete the files before `file`.
    pub fn drop_before(&self, file: u64) -> io::Result<()> {
        for n in files(&self.dir)?.range(..file) {
            fs::remove_file(self.dir.join(name(*n)))?;
        }
        Ok(())
    }

    pub fn read(&self, at: At) -> io::Result<Vec<u8>> {
        let mut bytes = vec![0; at.len as usize];
        File::open(self.dir.join(name(at.file)))?.read_exact_at(&mut bytes, at.offset)?;
        Ok(bytes)
    }

    /// The writer: takes whatever is waiting, writes it, and flushes once.
    fn run(&self) -> io::Result<()> {
        let mut open: Option<(u64, File)> = None;
        loop {
            let (waiting, upto) = {
                let mut w = self.lock();
                while w.waiting.is_empty() {
                    if w.closing {
                        return Ok(());
                    }
                    w = self.wake.wait(w).unwrap_or_else(|e| e.into_inner());
                }
                (std::mem::take(&mut w.waiting), w.lines)
            };
            for (n, bytes) in waiting {
                if open.as_ref().is_none_or(|(at, _)| *at != n) {
                    if let Some((_, file)) = open.take() {
                        file.sync_data()?;
                    }
                    open = Some((n, File::options().create_new(true).append(true).open(self.dir.join(name(n)))?));
                    File::open(&self.dir)?.sync_all()?;
                }
                if let Some((_, file)) = &mut open {
                    file.write_all(&bytes)?;
                }
            }
            if let Some((_, file)) = &open {
                file.sync_data()?;
            }
            self.safe.send_replace(upto);
        }
    }

    /// Ends the writer once everything is written, and waits for that: until then nobody else may have this folder.
    pub fn close(&self) {
        self.lock().closing = true;
        self.wake.notify_one();
        if let Some(writer) = self.writer.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = writer.join();
        }
    }
}
