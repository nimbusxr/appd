//! The system calls a server's process has: what workerd makes, seen by running it (docs/adrs/0090),
//! and beside each the others of its kind that a next version, or its C library, may make instead.
//! None of them mounts, loads, debugs, or opens anything but a file and a connection. `memfd_create` is
//! left out on purpose: a file that is only in memory is nowhere, so Landlock, which goes by where a
//! file is, would let it be started as a program.
use crate::filter::Rule;
use libc::*;

#[cfg(target_arch = "aarch64")]
pub const KIND: u32 = 0xC000_00B7;
#[cfg(target_arch = "x86_64")]
pub const KIND: u32 = 0xC000_003E;

const ANY: &[c_long] = &[
    // Memory. What runs WebAssembly makes code of it: `mprotect` may make memory executable.
    SYS_brk, SYS_mmap, SYS_munmap, SYS_mremap, SYS_mprotect, SYS_madvise, SYS_membarrier, SYS_msync, SYS_mincore, SYS_pkey_alloc, SYS_pkey_free, SYS_pkey_mprotect,
    // Threads, and waiting for one another.
    SYS_futex, SYS_set_robust_list, SYS_get_robust_list, SYS_rseq, SYS_set_tid_address, SYS_gettid, SYS_getpid, SYS_getppid, SYS_sched_yield, SYS_sched_getaffinity, SYS_sched_getparam, SYS_sched_getscheduler,
    SYS_getpriority, SYS_exit, SYS_exit_group, SYS_wait4, SYS_waitid, SYS_restart_syscall, SYS_prctl,
    // Signals.
    SYS_rt_sigaction, SYS_rt_sigprocmask, SYS_rt_sigreturn, SYS_rt_sigtimedwait, SYS_rt_sigqueueinfo, SYS_rt_sigsuspend, SYS_rt_sigpending, SYS_sigaltstack, SYS_signalfd4, SYS_tgkill, SYS_tkill, SYS_kill,
    // The time, and chance.
    SYS_clock_gettime, SYS_clock_getres, SYS_clock_nanosleep, SYS_nanosleep, SYS_gettimeofday, SYS_timerfd_create, SYS_timerfd_settime, SYS_timerfd_gettime, SYS_getrandom,
    // Files, and which: Landlock says.
    SYS_openat, SYS_close, SYS_close_range, SYS_read, SYS_write, SYS_readv, SYS_writev, SYS_pread64, SYS_pwrite64, SYS_preadv, SYS_pwritev, SYS_preadv2, SYS_pwritev2, SYS_lseek, SYS_fstat, SYS_newfstatat, SYS_statx,
    SYS_statfs, SYS_fstatfs, SYS_faccessat, SYS_faccessat2, SYS_getdents64, SYS_readlinkat, SYS_getcwd, SYS_ftruncate, SYS_truncate, SYS_fallocate, SYS_fsync, SYS_fdatasync, SYS_sync_file_range, SYS_flock, SYS_fcntl, SYS_dup, SYS_dup3,
    SYS_mkdirat, SYS_unlinkat, SYS_renameat2, SYS_linkat, SYS_symlinkat, SYS_utimensat, SYS_fchmod, SYS_fchmodat, SYS_fchown, SYS_fchownat, SYS_umask, SYS_fadvise64, SYS_copy_file_range, SYS_sendfile, SYS_splice, SYS_ioctl,
    // Connections, and waiting for any of them.
    SYS_socketpair, SYS_bind, SYS_listen, SYS_accept, SYS_accept4, SYS_connect, SYS_shutdown, SYS_getsockname, SYS_getpeername, SYS_getsockopt, SYS_setsockopt, SYS_sendto, SYS_recvfrom, SYS_sendmsg, SYS_recvmsg, SYS_sendmmsg, SYS_recvmmsg,
    SYS_pipe2, SYS_eventfd2, SYS_epoll_create1, SYS_epoll_ctl, SYS_epoll_pwait, SYS_epoll_pwait2, SYS_ppoll, SYS_pselect6,
    // What it is, and what it may have.
    SYS_uname, SYS_sysinfo, SYS_getuid, SYS_geteuid, SYS_getgid, SYS_getegid, SYS_getgroups, SYS_getrusage, SYS_prlimit64, SYS_getrlimit, SYS_times, SYS_getcpu,
    // To become the program. Landlock says which there is to become.
    SYS_execve,
];
/// The same under the names they had before, which arm64 never got.
#[cfg(target_arch = "x86_64")]
const OLDER: &[c_long] = &[
    SYS_open, SYS_stat, SYS_lstat, SYS_access, SYS_readlink, SYS_mkdir, SYS_rmdir, SYS_unlink, SYS_rename, SYS_renameat, SYS_link, SYS_symlink, SYS_chmod, SYS_chown, SYS_dup2, SYS_pipe, SYS_poll, SYS_select, SYS_epoll_create, SYS_epoll_wait, SYS_eventfd, SYS_getdents, SYS_time, SYS_arch_prctl, SYS_vfork,
    SYS_setrlimit,
];
#[cfg(target_arch = "aarch64")]
const OLDER: &[c_long] = &[SYS_renameat, SYS_setrlimit];

pub fn rules() -> Vec<Rule> {
    let families = [AF_UNIX, AF_INET, AF_INET6].map(|family| family as u32).to_vec();
    // A thread or a process as this one, in none of the kernel's rooms of its own (namespaces).
    let rooms = (CLONE_NEWNS | CLONE_NEWCGROUP | CLONE_NEWUTS | CLONE_NEWIPC | CLONE_NEWUSER | CLONE_NEWPID | CLONE_NEWNET) as u32;
    // `clone3` says the same where a filter cannot look: it does not exist, and `clone` is used.
    let mut rules = vec![Rule::One(SYS_socket as u32, 0, families), Rule::Without(SYS_clone as u32, 0, rooms)];
    rules.extend(ANY.iter().chain(OLDER).map(|call| Rule::Any(*call as u32)));
    rules
}
