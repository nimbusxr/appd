# How Distribution should work, and what that rests on

Status: built. [README](README.md) says which component does what, and `acceptance/features/examples/distribution`
holds each step.

The first version was written from general knowledge. This one follows what the systems used in
real distribution centers do. Read in December 2026. Where no source answered, it says so.

## The flow

| Step | What happens | Rests on |
|---|---|---|
| Notice | The supplier says beforehand what is on the truck, pallet by pallet | [Microsoft: inbound loads][in] |
| Receive | Each pallet is scanned by its own number (SSCC). Item, batch and best-before come from the notice. Fewer, more or damaged is recorded against it | [Microsoft][in], [GS1 Sweden: pallet labels][gs1] |
| Put away | The whole pallet goes to bulk storage, by somebody certified for a lift, and keeps its number there | [Oracle: license plates][lpn], [OSHA 1910.178][osha] |
| Refill | A pick shelf below its minimum asks for a refill from bulk | [Microsoft: replenishment][rep] |
| Allocate | First to expire first, then first in. Whole pallets from bulk, less than a pallet from pick shelves | [Oracle: rules engine][rules] |
| Pick | The shelf is scanned, then the batch. Fewer there than the figure said: the shelf goes to zero, the rest is looked for elsewhere, and somebody is asked to count | [Microsoft: short picks][short] |
| Count | A difference changes nothing until a supervisor accepts it | [Microsoft: cycle counting][count] |
| Pack | Online orders go in cartons at a pack station. Full pallets for a store do not | [Modern Materials Handling][mmh], [Microsoft: packing][pack] |
| Stage, load | Goods wait in a lane. The door is scanned, then every pallet and carton. With one missing the truck is not closed, unless somebody takes it off the shipment | [Oracle: shipping][ship] |
| Leave | Stock leaves the books when the truck does, and the receiver is told what is on it | [Oracle: shipping][ship] |

## When a connection is gone

Each center has nodes of its own, on machines in the building, enrolled for that center. The desks,
the dock doors, the pack stations and the handhelds go through them, and they go to the origin. So
there are two different things to lose, and they are not alike:

| What is gone | Who decides in the building | What people notice |
|---|---|---|
| The way out of the building | The center's own node, for everybody in it. One place hands out the jobs, so nobody is given another's | Nothing new comes from outside: no new orders, no holds set elsewhere |
| The signal in one aisle | The handheld, for whoever holds it, from the work it fetched ahead | Two people can do the same job, and it is found afterwards |
| One of the center's three servers | The other two: one of them has the node within twenty seconds | What they do waits that long. What they look at does not |
| All three | The origin, directly. With the way out gone as well, each handheld for itself | As in an aisle |

A handheld asks its center's node before the origin ([ADR 79][first]). Three servers in the building are
that node ([ADR 87][servers]); a small site may do with one.

A vendor of handheld software says SAP's own handhelds are "designed exclusively for online
processing" ([PreBilt][off]). SAP's page on it could not be read. Theirs works by fetching work
beforehand and keeping it for one person. It does not say what happens when two people did conflicting
things, and no source read so far says how a center's own machines share the work with its handhelds.
These are therefore our decisions:

- Putting away, refilling, picking, counting, packing and loading go on. Work is fetched ahead.
- Two people can take from one pallet without knowing of each other. Both took it: the pallet's figure
  says so, and if it falls below zero somebody is asked to count.
- **A truck can leave too.** Nothing in the building can hold a truck because the network is down: it
  would leave all the same, and the books would be wrong. The door checks the holds it knows of, says
  how old that is, and whoever sends the truck off decides. Holds are settled by merge, so one that
  any handheld in the building has heard of reaches the door from it, with no way out to the origin.
  If a hold turns out to have been missed, the shipment is listed at once, with the truck and where it
  went, so that it is stopped at the other end.
- A center that handles goods where that is not good enough can ask for a connection for those goods.
  That is its choice, in its composition, and not the default.

## A batch on hold

Business Central blocks a batch for all transactions or for some ([Microsoft][hold]). None of the
pages says what becomes of stock that was picked or loaded already. Ours: it is not allocated or
refilled any more; what is picked goes to quarantine and is replaced; what is loaded is taken
off before the truck leaves; and what has left is listed, with where it went.

What is on a shelf or a pallet stays there, and nobody is sent to it. Only what waits in the lane or is
on a truck would leave, so only that is taken aside.

## Decisions of ours

No source answered these, or the sources differ.

| Question | What we do |
|---|---|
| What is a whole pallet? | One that nobody has taken anything from. An opened one refills shelves, and is never sent |
| Somebody with no signal picks what was given up meanwhile | It counts: the goods are off the shelf. What was found in its place is not wanted any more. If its batch is on hold, it is taken aside within two minutes of their return |
| When is a truck gone? | When somebody at the door says so. That is a fact, and stands even if the origin would have refused it |
| Who counts after a short pick? | Whoever is given the job next. They are not told how many there should be |
| What does assurance look at? | What each team promised and did not do in time, what left with a batch on hold, and a random share of cartons, opened before they are loaded |
| Somebody late has no signal | Nobody can say that they are late. It says when they were last heard from |

## What mission control shows

On-time shipments and dock-to-stock time. They lead the most used of the 36 measures in
[WERC's 2026 report][werc]. The free summary gives no formulas, so these are ours:

- **On-time shipments:** of the shipments that left, how many left no later than they were due.
- **Dock to stock:** of the pallets put away, how many were within an hour of being received.

## Left out, and known to be

Telling the receiver what is on the way, real SSCC numbers and their labels (`P-` and `C-` numbers
stand for them), pallets with several things on them, goods going back into stock once their batch is
let go again, and a rule that whoever packed a carton does not check it.

Appointments and the yard, returns, freight booking and bills of lading, serial numbers, waves,
labour planning, conveyors and robots.

[in]: https://learn.microsoft.com/en-us/dynamics365/supply-chain/warehousing/inbound-load-handling
[gs1]: https://gs1.se/en/guides/how-to-guides/labeling-the-pallet/rules-and-recommendations/
[lpn]: https://docs.oracle.com/cd/E18727_01/doc.121/e13434/T210618T210923.htm
[osha]: https://www.osha.gov/laws-regs/regulations/standardnumber/1910/1910.178
[rep]: https://learn.microsoft.com/en-us/dynamics365/supply-chain/warehousing/replenishment
[rules]: https://docs.oracle.com/cd/E26401_01/doc.122/e48828/T210618T210921.htm
[short]: https://learn.microsoft.com/en-us/dynamics365/supply-chain/warehousing/tasks/set-up-short-picking-item-reallocation
[count]: https://learn.microsoft.com/en-us/dynamics365/supply-chain/warehousing/cycle-counting
[pack]: https://learn.microsoft.com/en-us/dynamics365/supply-chain/warehousing/packing-containers
[mmh]: https://www.mmh.com/article/warehouse_basics_sign_seal_and_deliver_on_customer_promises
[ship]: https://docs.oracle.com/cd/E26401_01/doc.122/e48830/T211976T430470.htm
[off]: https://docs.prebilt.com/prebilt-ewm/configuration-guide/online-offline-warehouse-blackspots
[hold]: https://learn.microsoft.com/en-us/dynamics365/business-central/qms-lot-blocking-unblocking
[first]: ../../docs/adrs/0079-a-node-asks-another-node-before-the-origin.md
[servers]: ../../docs/adrs/0087-an-edge-server-runs-the-device-host-inside-workerd.md
[werc]: https://www.mmh.com/article/wercs_2026_dc_measures_report_delivers_benchmarks
