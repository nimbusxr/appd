# ADR 82: How long an answer took is measured by whoever gave it, in steps that are the same everywhere

Status: accepted

**In the context of** people who promise that something answers in time, and want to know how much
of that promise is left,
**facing** that appd counts how changes ended (ADR 76) and says nothing of how long anybody waited,
nor of the requests that only look, which are most of them; that averages and percentiles worked
out in each process cannot be put together afterwards; and that the ledger, which every change
goes through, is no place to write down every look,
**we decided for** the host measuring every request it answers for a component, with nothing for a
team to write. Each process adds up what it answered by the minute, in fixed steps of time, and
hands that over every ten seconds to an object of the application's own, which is not the ledger,
**and neglected** a time limit in the manifest, counted as kept or not (it could not be changed
afterwards, and the limit is the application's to choose), percentiles (they cannot be added up),
steps that grow by a factor (finer, but 300 milliseconds or 3 seconds, which people choose as
limits, would always be an estimate), and one write for each look,
**to achieve** that "how many were answered within a second" is exact, for any time, version,
region and side of a rollout, and can be asked about last week with a limit chosen today,
**accepting** that a process that dies or is stopped takes up to ten seconds of its measurements with it, and that
the way between the person and the host is not in the number,
**because** a time is a measurement and not a fact somebody relies on: a few lost ones change no
answer, while counts (ADR 76) stay exact.

## Detail

- **The steps**, in milliseconds: 10, 20, 50, 100, 200, 300, 500, 1000, 2000, 3000, 5000, 10000,
  30000, and longer. A limit is one of them; for any other appd says so and does not guess.
- **From when until when.** From when the host has the request until its answer is whole: who asks,
  their conditions, waiting for others and trying again are all in it. A change that is finished
  after its host died is measured from when it was first begun, so a crash shows as a long wait.
  What is read in the same round trip after a change (`x-then`) is a look with a time of its own.
  It is kept in the minute in which it was answered.
- **What is kept:** the component that served it, its version, the side of every split component,
  the address as its manifest writes it (`GET /orders/:id`), the region, and whether it was
  answered, refused or failed, each with times of its own. Never the address itself, nor who asked.
  The region is read from the name of the process (`east-a-1`). What devices answered by
  themselves is together under `nodes`: a device's region says nothing of where it was.
- **Not measured:** what is run every so often (nobody waits), a page that listens for changes,
  what was answered from the ledger because it was sent twice, and what no component answered: an
  address nobody serves, somebody who has to sign in first, and on a device that is cut off what it
  cannot do, or only keeps for the origin to decide.
- **With no connection** whoever answers measures: an enrolled device adds up the same way and hands
  it over when it is back, for the minutes in which it happened. A person's own device is not
  asked: it could claim any number of answers. What it passes on is measured where it is answered.
  An enrolled one is believed about the scopes it was enrolled for, not later than now and not
  more than 30 days ago. What it did hours ago it keeps by the hour.
- **Late work.** What was done with no connection is not timed again when it arrives. How long it
  took to arrive is kept instead, in steps of 1, 5 and 15 minutes, 1, 4 and 12 hours, 1 and 7 days,
  in the minute in which it arrived, by the clock of the device that made it. What had been
  carried out here already, before the device was cut off, is not late.
  What has not arrived yet cannot be in there: that a device was not heard from is known elsewhere
  (`appd embeds`).
- **Once.** What is handed over is numbered by its sender, so nothing is added twice. While the
  object cannot be reached it is kept, and added up further. What was sent and may have been taken
  is sent again as it was, under its number, and what came since goes after it.
- **How long it is kept:** by the minute for 6 hours, by the hour for 35 days, by the day for 400.
  Tried out with 44 components, four addresses each, two regions and six components in a rollout,
  all of them busy every minute: 460 bytes a row, 112 rows a minute, about 80 MB in all.
  It is written to all three at once, so nothing is moved from one to the other later, and a
  month is read as days.
- **To ask:** `appd times <app> [--within 1000]`, `GET /_admin/apps/{app}/times`, and for a
  component that was let in (ADR 77) in the same answer as the counts, with the same limits on
  what it may see. The process that is asked hands over what it has first. What others have
  measured is in the answer within ten seconds.
- appd has no word for a promise, a target or a budget: they are the application's, which works
  them out from these numbers.
- **Not seen:** a request that reached no host. When a whole region is away nobody there measures.
