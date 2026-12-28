//! The two things the kernel is told: which files (Landlock) and which system calls (seccomp).
use crate::{calls, filter};
use std::ffi::CString;
use std::io::Error;
use std::os::fd::RawFd;

// What Landlock can hold a program to, as its versions brought it (linux/landlock.h).
const EXECUTE: u64 = 1;
const WRITE_FILE: u64 = 1 << 1;
const READ_FILE: u64 = 1 << 2;
const READ_DIR: u64 = 1 << 3;
const TRUNCATE: u64 = 1 << 14;
const IOCTL_DEV: u64 = 1 << 15;
const RULE_PATH: libc::c_int = 1;
const ASK_VERSION: u32 = 1;
/// Everything there is to do with a file: the thirteen of the first version, linking from one
/// directory into another, truncating, and speaking to a device.
const fn all(version: i64) -> u64 {
    match version {
        1 => (1 << 13) - 1,
        2 => (1 << 14) - 1,
        3 | 4 => (1 << 15) - 1,
        _ => (1 << 16) - 1,
    }
}
/// What of that a rule for one file may say.
const OF_A_FILE: u64 = EXECUTE | WRITE_FILE | READ_FILE | TRUNCATE | IOCTL_DEV;

#[repr(C)]
struct Ruleset {
    files: u64,
    network: u64,
    scoped: u64,
}
#[repr(C, packed)]
struct Under {
    allowed: u64,
    parent: RawFd,
}

fn failed(what: &str) -> String {
    format!("{what}: {}", Error::last_os_error())
}
/// What a call answered, or what went wrong.
fn done(answer: libc::c_long, what: &str) -> Result<libc::c_long, String> {
    if answer < 0 { Err(failed(what)) } else { Ok(answer) }
}

/// From here on this process reads under `read`, also writes under `write`, and starts `program` only.
pub fn confine(read: &[String], write: &[String], program: Option<&str>) -> Result<(), String> {
    // SAFETY: plain numbers.
    done(unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) }.into(), "no new privileges")?;
    // SAFETY: asks for a number.
    let version = unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, 0usize, 0usize, ASK_VERSION) };
    if version < 1 {
        // In gVisor, say, whose own kernel has none: there the files are the sandbox's to hold.
        eprintln!("[confined] this kernel cannot hold a program to its files (Landlock): only its system calls are limited");
    } else {
        files(version, read, write, program)?;
    }
    system_calls()
}

fn files(version: i64, read: &[String], write: &[String], program: Option<&str>) -> Result<(), String> {
    // From version 6 on: no signals to, and no abstract sockets of, whoever is outside.
    let set = Ruleset { files: all(version), network: 0, scoped: if version >= 6 { 3 } else { 0 } };
    let size = if version >= 6 { 24 } else if version >= 4 { 16 } else { 8usize };
    // SAFETY: the kernel reads `size` bytes of `set`, which has at least as many.
    let rules = done(unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, &raw const set, size, 0) }, "a set of rules")? as RawFd;
    let allow = |path: &str, what: u64| -> Result<(), String> {
        let name = CString::new(path).map_err(|e| e.to_string())?;
        // SAFETY: `name` ends with a zero; the descriptor is closed below.
        let parent = done(unsafe { libc::open(name.as_ptr(), libc::O_PATH | libc::O_CLOEXEC) }.into(), path)? as RawFd;
        let directory = std::fs::metadata(path).is_ok_and(|m| m.is_dir());
        let one = Under { allowed: what & all(version) & if directory { u64::MAX } else { OF_A_FILE }, parent };
        // SAFETY: `one` lives until the call is over.
        let said = done(unsafe { libc::syscall(libc::SYS_landlock_add_rule, rules, RULE_PATH, &raw const one, 0) }, path);
        // SAFETY: it is ours.
        unsafe { libc::close(parent) };
        said.map(|_| ())
    };
    // What is not there cannot be read either.
    for path in read.iter().filter(|path| std::fs::exists(path).unwrap_or(false)) {
        allow(path, READ_FILE | READ_DIR)?;
    }
    for path in write {
        allow(path, all(version) & !EXECUTE & !IOCTL_DEV)?;
    }
    if let Some(program) = program {
        allow(program, READ_FILE | EXECUTE)?;
        // What the kernel starts a program with that has libraries.
        for loader in ["/lib/ld-linux-aarch64.so.1", "/lib64/ld-linux-x86-64.so.2"] {
            if std::fs::exists(loader).unwrap_or(false) {
                allow(loader, READ_FILE | EXECUTE)?;
            }
        }
    }
    // SAFETY: `rules` is the set made above.
    done(unsafe { libc::syscall(libc::SYS_landlock_restrict_self, rules, 0) }, "its files")?;
    // SAFETY: it is ours.
    unsafe { libc::close(rules) };
    Ok(())
}

fn system_calls() -> Result<(), String> {
    let mut steps = filter::filter(calls::KIND, &calls::rules());
    let program = libc::sock_fprog { len: u16::try_from(steps.len()).map_err(|e| e.to_string())?, filter: steps.as_mut_ptr().cast() };
    // What is refused is written to the kernel's log (`type=1326`): what the list lacks, or what somebody tried.
    // SAFETY: a `Step` is laid out as a `sock_filter`, and the kernel copies them before it answers.
    let set = |how: libc::c_ulong| done(unsafe { libc::syscall(libc::SYS_seccomp, libc::SECCOMP_SET_MODE_FILTER, how, &raw const program) }, "its system calls");
    // gVisor's kernel holds to a filter and writes nothing down.
    set(libc::SECCOMP_FILTER_FLAG_LOG).or_else(|_| set(0)).map(|_| ())
}

/// Becomes the program. Answers only if that went wrong.
pub fn become_it(program: &[String]) -> String {
    use std::os::unix::process::CommandExt;
    format!("{}: {}", program[0], std::process::Command::new(&program[0]).args(&program[1..]).exec())
}

/// Starts `program`, which is on no disk: Landlock goes by where a file is, and this one is nowhere.
fn from_memory(program: &[u8]) -> bool {
    use std::io::Write;
    use std::os::fd::{AsRawFd, FromRawFd};
    // SAFETY: the name ends with a zero; the descriptor is this file's from here on.
    let mut file = match unsafe { libc::memfd_create(c"tried".as_ptr(), 0) } {
        ..0 => return false,
        fd => unsafe { std::fs::File::from_raw_fd(fd) },
    };
    file.write_all(program).is_ok() && std::process::Command::new(format!("/proc/self/fd/{}", file.as_raw_fd())).arg("--nothing").status().is_ok()
}

/// What came of trying what it should not be able to do: "refused", or what it could. `code`: some program's.
pub fn tried(code: &[u8]) -> String {
    let could = |went: bool| if went { "possible" } else { "refused" };
    // SAFETY: each asks the kernel for something with plain numbers or strings that end with a zero.
    let calls = unsafe {
        [
            ("raw socket", libc::socket(libc::AF_PACKET, libc::SOCK_RAW, 0) >= 0),
            ("kernel socket", libc::socket(libc::AF_NETLINK, libc::SOCK_RAW, 0) >= 0),
            ("namespace", libc::unshare(libc::CLONE_NEWUSER) == 0),
            ("debug another process", libc::ptrace(libc::PTRACE_ATTACH, libc::getppid(), 0, 0) == 0),
            ("mount", libc::mount(c"none".as_ptr(), c"/tmp".as_ptr(), c"tmpfs".as_ptr(), 0, std::ptr::null()) == 0),
            ("load into the kernel", libc::syscall(libc::SYS_bpf, 0, 0, 0) >= 0 || *libc::__errno_location() != libc::ENOSYS),
            ("io_uring", libc::syscall(libc::SYS_io_uring_setup, 1, 0) >= 0 || *libc::__errno_location() != libc::ENOSYS),
            ("another's memory", libc::syscall(libc::SYS_process_vm_readv, libc::getppid(), 0, 0, 0, 0, 0) >= 0),
        ]
    };
    let files = [
        ("read /etc/passwd", std::fs::read("/etc/passwd").is_ok()),
        ("list /", std::fs::read_dir("/").is_ok()),
        ("write to /tmp", std::fs::write("/tmp/tried", "x").is_ok()),
        ("start a shell", std::process::Command::new("/bin/sh").arg("-c").arg("true").status().is_ok()),
        ("start a program from memory", from_memory(code)),
    ];
    let said: Vec<String> = calls.iter().chain(&files).map(|(what, went)| format!("\"{what}\":\"{}\"", could(*went))).collect();
    format!("{{{}}}", said.join(","))
}
