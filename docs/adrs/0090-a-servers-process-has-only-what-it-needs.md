# ADR 90: A server's process has only what it needs of its system, and may be put in gVisor

Status: accepted

**In the context of** components kept apart by V8, in a process on a server's own kernel,
**facing** that a mistake in V8 would put whoever used it into that process, which ran as root and had all
the system calls and files a container has,
**we decided for** two layers around it: the image starts workerd as nobody in particular, with the files and
system calls it needs and no others, which the kernel holds it to for good (Landlock and seccomp); and an
operator may run the same image in gVisor, which puts a kernel of its own between the two,
**and neglected** gVisor always (a request that looks costs up to two thirds more processor time in it, one that
changes something three times as much, and not every platform has it), a virtual machine for each server (Firecracker: it wants the hardware's own support, which
rented machines often do not hand on), a profile each platform is told to apply (whoever forgets it has
nothing, and nobody notices), and a process for each component,
**to achieve** that getting out of V8 is not yet getting anywhere,
**accepting** a list of system calls that a new version of workerd may outgrow,
**because** what a process never needs can be taken from it at no cost that we could measure.

## Detail

- **`appd-confined`** (`framework/server/confined`) says to the kernel what the process may do, and then becomes
  workerd. It reads `/app`, its libraries, `/proc`, and what TLS and looking up a name need. It writes to its
  own state. It may start `workerd` and nothing else: no shell. It can neither look into another process nor
  send it a signal.
- **A file that is only in memory** (`memfd_create`) is nowhere, so what goes by where a file is lets it be
  started as a program. The call for one is therefore not on the list below. It was at first, and one
  could: what the launcher tries (`appd-confined --try`) did not include it.
- **System calls** are a list of what it has (`calls.rs`), not of what it lacks: 144 of the more than 300 there are.
  The others do not exist for it. What is refused is written to the kernel's log (`type=1326`), which is where
  to look after a new workerd, and for who tried something. Seen so far: `clone3`, which is refused on purpose,
  since what it asks for cannot be looked at; the C library then uses `clone`.
- **It does not need the platform.** The container's own settings come on top (`cap_drop`, `read_only`,
  `no-new-privileges`, in `framework/server/edge/compose.yaml`). A scenario takes them all away, and what the process may
  not do is refused all the same.
- **Where the kernel has no Landlock** it says so when it starts, and has the system calls only. That is
  so in gVisor, which holds a container to its files itself.
- **gVisor** is the platform's to switch on: `runtimeClassName: gvisor` on Kubernetes, `--runtime=runsc` with
  Docker. Nothing in appd changes. The scenarios that one host can show pass with the host in it (release
  20261224.0, arm64; `axx run --profile gvisor`): 441 of 450 with sixteen at a time, and the other nine, whose
  pages took longer than the ten seconds a scenario waits, with six. The edge servers were not run in it.
- **What each costs**, in processor time for a request, with the retail store on three hosts beside each
  other that took turns (nine rounds of half a second, 24 December 2026):

  | | As it is | With `appd-confined` | In gVisor as well |
  |---|---|---|---|
  | A list of products | 0.65 ms | 0.62 | 0.79 |
  | A whole screen | 7.2 ms | 6.8 | 11.9 |
  | A change that is kept | 2.2 ms | 2.1 | 6.3 |
  | A component that computes | 17.0 ms | 17.0 | 18.5 |

  The first difference is less than what the rounds differed by. gVisor's is least for what only computes, and
  most for a change, which goes to the disk.
- **What stays as it was.** Someone who gets out of V8 is in a process with every team's components, that
  can reach the store and has its key. Keeping components one does not trust in processes of their own was
  left out.
- **A follower** (`appd-relay`) runs no component and is not started this way. It too is nobody in
  particular, in a container that can only be read.
