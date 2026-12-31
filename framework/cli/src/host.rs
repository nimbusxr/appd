//! Running a host: workerd, with what this program carries, until somebody ends it.
use crate::args::Args;
use crate::ask::{api, management, operators_here, path, set, url, Address, Done, Wrong};
use crate::places::{keep, kept, workerd};
use crate::{carried, make, voice};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::time::Duration;

/// Whether somebody listens at an address.
fn taken(url: &str) -> Done<bool> {
    use std::net::{TcpStream, ToSocketAddrs};
    let all = Address::of(url)?.listens().to_socket_addrs().map_err(|e| format!("{url}: {e}"))?;
    Ok(all.into_iter().any(|at| TcpStream::connect_timeout(&at, Duration::from_secs(1)).is_ok()))
}
fn answering() -> Done<()> {
    // (It is there within a tenth of a second. One that has much to read takes longer.)
    for wait in std::iter::repeat_n(10, 100).chain(std::iter::repeat_n(100, 590)) {
        if api("GET", "/_health", None).is_ok_and(|it| it.status == 200) { return Ok(()); }
        std::thread::sleep(Duration::from_millis(wait));
    }
    Err("the host did not answer in a minute".into())
}

/// What happens to a command that runs a host.
enum News { Ended(Child), Told, Done(Done<()>) }

static WAKES: AtomicI32 = AtomicI32::new(-1);
extern "C" fn signaled(_: libc::c_int) {
    // SAFETY: of what a signal's handler may call, this is one; the byte is ours.
    unsafe { libc::write(WAKES.load(Ordering::Relaxed), [1u8].as_ptr().cast(), 1); }
}
/// Hears that somebody ends this command, from now on.
fn told(news: Sender<News>) -> Done<()> {
    let mut ends = [0; 2];
    // SAFETY: a pipe of our own, whose two ends are open for as long as this program runs; and a handler that does no more than write to it.
    unsafe {
        if libc::pipe(ends.as_mut_ptr()) != 0 { return Err("this system gave no pipe".into()); }
        for end in ends { libc::fcntl(end, libc::F_SETFD, libc::FD_CLOEXEC); }
        WAKES.store(ends[1], Ordering::Relaxed);
        for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
            let mut how: libc::sigaction = std::mem::zeroed();
            how.sa_sigaction = signaled as extern "C" fn(libc::c_int) as usize;
            how.sa_flags = libc::SA_RESTART;
            libc::sigaction(signal, &how, std::ptr::null_mut());
        }
    }
    let from = ends[0];
    std::thread::spawn(move || {
        let mut byte = 0u8;
        // SAFETY: it reads one byte into one of ours.
        while unsafe { libc::read(from, (&raw mut byte).cast(), 1) } < 0 {}
        let _ = news.send(News::Told);
    });
    Ok(())
}

/// Where the helper listens that makes the encrypted connections which take a certificate, or an authority of the operator's own (framework/tls): in a folder
/// that nobody else on this machine can open, and which goes with this command.
struct Tls(PathBuf);
impl Tls {
    /// It runs for as long as this command does. `files`: those with the operator's own authorities.
    fn starts(files: Option<&str>) -> Done<Tls> {
        // (The address of a socket takes a hundred letters. Where the usual folder has more than that, there is /tmp.)
        let usual = std::env::temp_dir();
        let place = if usual.as_os_str().len() > 70 { PathBuf::from("/tmp") } else { usual };
        let mut name: Vec<u8> = [place.join("appd-XXXXXX").as_os_str().as_encoded_bytes(), &[0]].concat();
        // SAFETY: it writes six letters into our own text, which ends with a zero. The folder is new, and this user's alone.
        if unsafe { libc::mkdtemp(name.as_mut_ptr().cast()) }.is_null() { return Err(format!("{}: {}", place.display(), std::io::Error::last_os_error()).into()); }
        name.pop();
        let it = Tls(PathBuf::from(String::from_utf8_lossy(&name).into_owned()));
        let files = files.unwrap_or("").split(',').filter(|file| !file.is_empty()).map(path).collect();
        std::thread::spawn(appd_tls::starts(&it.socket(), appd_tls::Files::of(files)?)?);
        Ok(it)
    }
    fn socket(&self) -> PathBuf { self.0.join("tls") }
}
impl Drop for Tls {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

/// Runs the host until this command is told to end. `then`: what is to be done once it answers; `besides`: what else it is told, by its environment.
pub fn hosting(args: &Args, besides: &[(&str, &str)], then: impl FnOnce(String) -> Done<()> + Send + 'static) -> Done<()> {
    let data = args.flag("data").map_or_else(|| kept("data"), path);
    let (http, managed) = (url(), management()?);
    // (Whoever is there would be taken for the host that is started here.)
    for url in [&http, &managed] { if taken(url)? { return Err(format!("something listens at {url} already: end it, or say another port with --port <n>").into()); } }
    if args.is("fresh") && data.exists() { fs::remove_dir_all(&data).map_err(|e| format!("{}: {e}", data.display()))?; }
    fs::create_dir_all(&data).map_err(|e| format!("{}: {e}", data.display()))?;
    // APPD_INSPECT=9229 opens V8's inspector there: each isolate's heap, for when one runs out. It looks into one thread only.
    let inspect = set("APPD_INSPECT");
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get()).min(4);
    let said = args.number("threads")?.map(|n| n as usize).or_else(|| set("APPD_THREADS").map(|n| n.parse().unwrap_or(1)));
    let threads = if inspect.is_some() { 1 } else { said.unwrap_or(cores).max(1) };
    let mut told_it: Vec<String> = vec!["serve".into(), "--experimental".into()];
    let tls = Tls::starts(args.flag("authority"))?;
    told_it.push(format!("--external-addr=tls=unix:{}", tls.socket().display()));
    if threads > 1 { told_it.extend(["--multithreaded".into(), "--loops".into(), threads.to_string()]); }
    told_it.extend(inspect.map(|port| format!("--inspector-addr=127.0.0.1:{port}")));
    // It listens where the commands look for it (APPD_URL), so that several can run beside each other.
    for (name, url) in [("http", &http), ("management", &managed)] { let at = Address::of(url)?; told_it.push(format!("--socket-addr={name}={}:{}", at.host, at.listens().1)); }
    let program = workerd()?;
    let (news, hears) = channel();
    let start = |child: &mut Option<u32>| -> Done<()> {
        let host = carried::host()?;
        let it = Command::new(&program).args(&told_it).arg(host.join("framework/host/workerd.capnp")).arg("-d").arg(format!("state={}", data.display()))
            .envs(besides.iter().copied()).env("APPD_OPERATORS", operators_here()?).spawn().map_err(|e| format!("{} did not start: {e}", program.display()))?;
        *child = Some(it.id());
        // (One that was given a port of its own runs beside another, which has this name.)
        let _ = fs::write(kept(&args.flag("port").map_or_else(|| "host.pid".into(), |port| format!("host-{port}.pid"))), it.id().to_string());
        let news = news.clone();
        std::thread::spawn(move || {
            // (Nobody else has this number until somebody asks how it ended, which is done where it may be killed.)
            // SAFETY: it only waits for a child of ours, and writes what it says into one of ours.
            unsafe { let mut info: libc::siginfo_t = std::mem::zeroed(); while libc::waitid(libc::P_PID, it.id() as _, &mut info, libc::WEXITED | libc::WNOWAIT) != 0 && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {} }
            let _ = news.send(News::Ended(it));
        });
        Ok(())
    };
    told(news.clone())?;
    let mut child = None;
    let answers = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let outcome = start(&mut child).and_then(|()| {
        let at_port = args.is("port");
        let (says, is_there, how) = (news.clone(), answers.clone(), format!("managed at {managed}, with {} and its data in {}", if threads == 1 { "one thread".into() } else { format!("{threads} threads") }, data.display()));
        std::thread::spawn(move || { let it = answering().and_then(|()| { is_there.store(true, Ordering::Release); if at_port { voice::say(&format!("the other commands find this host with APPD_URL={}", url())); } then(how) }); let _ = says.send(News::Done(it)); });
        loop {
            match hears.recv().map_err(|e| Wrong::from(e.to_string()))? {
                News::Told => return Ok(()),
                News::Done(it) => it?,
                News::Ended(mut it) => {
                    child = None;
                    let how = it.wait().map_or_else(|e| e.to_string(), make::how);
                    if !answers.load(Ordering::Acquire) { return Err(format!("the host did not start ({how})").into()); }
                    // It keeps nothing in memory that it cannot rebuild: if it dies, start it again.
                    voice::say(&format!("host exited ({how}); restarting"));
                    start(&mut child)?;
                }
            }
        }
    });
    // However this ends, the host has ended before it does, and the port is free. It is killed: told to end, it would wait for whoever
    // is still connected, which is as long as a page is open. What it has said is done is on the disk.
    if let Some(id) = child {
        // SAFETY: it is a child of ours whose end nobody has asked about yet, so the number is still its own.
        unsafe { libc::kill(id as libc::pid_t, libc::SIGKILL); }
        while let Ok(it) = hears.recv() { if let News::Ended(mut it) = it { let _ = it.wait(); break; } }
    }
    outcome
}

pub fn serve(args: &Args) -> Done<()> {
    keep(Path::new(".appd"))?;
    carried::whole()?;
    let dirs = make::all_crates(&args.rest)?;
    let (publishes, secrets) = (!args.is("no-publish"), args.flag("secrets").map(String::from));
    let artifacts = if publishes && !dirs.is_empty() { make::build_all(&dirs, &voice::building(&dirs, ""))? } else { vec![] };
    hosting(args, &[], move |how| {
        let defaults = if publishes { make::publish_defaults(None, None)?.len() } else { 0 };
        make::publish_all(&artifacts, None)?;
        if let Some(file) = &secrets { crate::ask::provide(file)?; }
        crate::ask::opened()?;
        voice::say(&format!("host ready at {}, {how}, with {} artifacts", url(), defaults + artifacts.len()));
        Ok(())
    })
}
