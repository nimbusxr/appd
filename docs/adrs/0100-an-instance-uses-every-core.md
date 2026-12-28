# ADR 100: An instance of appd uses every core, and more instances come after that

Status: accepted, changes in ADR 38 that the balancer sends an application's requests to one process, and adds threads to the
followers of ADR 56

**In the context of** servers with 8 to 64 cores, and a workerd process that does everything in one thread unless it is told
otherwise,
**facing** that an instance used one of a machine's cores, and that more instances on the same machine are more of
everything: more memory for the same components, more leases, more to look after, and 2.5 ms for a call between them,
**we decided for** one instance for each machine with a thread for each core (`--multithreaded --loops`), as far as there is
memory for what each thread loads; and a balancer that gives each request to the instance with the least to do,
**and neglected** an instance for each core (a call from one to another takes forty times as long as from one thread to
another), sending an application, or each person, always to the same instance (one application then never gets more than one
machine), and changing workerd so that threads share what they have loaded (V8 gives each its own),
**to achieve** that a bigger machine gets more done, before anybody needs a second one for more than safety,
**accepting** some 500 MB for each thread that has a large application's components loaded, that every instance loads every
application it is asked for, and that what everybody changes at the same moment is still one object, in one thread,
**because** scaling up is simpler than scaling out, and has to come first.

## Detail

- **How work is spread.** Each durable object belongs to one thread, by its name. A new connection goes to the thread that
  has the fewest; what is asked on it runs there, and asks the objects, wherever they are.
- **How many** (`framework/server/keeper.sh`): as many as the machine has cores, or the container may use, but no more than fit
  into `LIMIT_MB` at 500 MB each, with 500 MB left for the rest. `APPD_THREADS` says otherwise. `appd serve` on somebody's own machine takes four at most, and
  one where V8's inspector is to look into it, which workerd wants alone. An edge server is one node, which is one object: it has one.
- **Followers with threads** (`framework/relay/workerd`). Our change to workerd kept what it knows of the followers in one place,
  for one thread. Now one record of them is shared by the process, and each thread has its own connections to them. One
  thread alone asks who they are. workerd's own simulations, in which processes die and disks are lost at random, run with it,
  half of the processes with two threads.
- **The balancer** sent each application to one process, because every step of a request asked the supervisor and
  went to it. Now a request asks nobody but the records it needs (ADR 98), and it does not matter where it runs.
