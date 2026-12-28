# Distribution

A second application, and nothing like a shop: two distribution centers, Reno and Columbus.
Pallets come in by the truck, are put away and fill the shelves people pick from, and shipments are
picked, packed, loaded and sent off. People do it with a handheld that has to work where there is no
signal.

It follows what the systems used in real distribution centers do. [design.md](design.md) says what
each step rests on, what is our own decision, and what was left out.

```sh
mise run serve           # a host
mise run distribution    # in another terminal: composes it, works a morning, says where to open it
```

## How it is made

| Team | Components | What is theirs |
|---|---|---|
| Floor | `work`, `work-ui`, `work-overview` | What there is to do and who is doing it. `work` knows no kind of work |
| Inbound | `receiving`, `receiving-ui`, `putaway` | Deliveries, and the kind of work `put-away` |
| Stock control | `stock`, `stock-overview`, `holds`, `holds-ui`, `holds-desk`, `quarantine`, `counting`, `count-desk` | What is at each place and of which batch, what may not be sent, and the kinds `set-aside` and `count` |
| Replenishment | `refill`, `refill-work` | When a shelf is filled and from which pallet, and the kind `refill` |
| Outbound | `allocation`, `shipments`, `shipments-overview`, `picking`, `pallet-picking`, `packing` | Which goods go, and the kinds `pick`, `pick-pallet` and `pack` |
| Transport | `loading`, `trucks-ui` | What is on which truck, what has left, and the kind `load` |
| Assurance | `assurance`, `assurance-ui`, and `sampling` | That what was promised happens, and the kind `check` |
| Safety | `certified`, installed also as `supervisor` | Who may use the lift and until when, and who is a supervisor |

Both centers extend one template, `center`, and share nothing.

- **A kind of work is a component.** It registers with `work` and says how its jobs look and what
  doing one means. `sampling` is installed while the centers run: from then on some cartons are
  opened and counted before they are loaded. Taken out again, it gets no new ones and is gone when
  the last is done.
- **A condition that is neither a role nor a device.** `putaway`, `refill-work` and `pallet-picking`
  need `lift-certified`, which `certified` answers with a date. Someone whose certificate ran out
  is never handed lift work.
- **A team that does none of the work.** `assurance` asks each team what it promised and by when.
  What did not happen stays open under somebody's name until they say what was done about it.

## With no connection

| What is gone | Who decides | What becomes of it |
|---|---|---|
| The signal in an aisle | The handheld, from the work it fetched ahead | Done again at the origin afterwards. If two people did one job, the second is refused and kept for somebody to look at |
| The way out of the building | The building's own machine, for everybody in it | Nobody is given what somebody else has, and a hold set on one handheld reaches the door |

A truck can leave in both cases. If a batch turns out to have been on hold, the truck is listed with
where it went as soon as there is a connection.

## What it showed

- The default shell drew the shop's logo, its colours and the names of its screens on every
  application. An application says these now (`brand`, `mark`, `accent`, `layout`).
- A scope could import one name from two places, and one was passed over without a word. It is
  refused now.
- A device could not tell a record it was not given from one that does not exist, so work with no
  signal needed `/work/ahead`: what comes next, whole, sent ahead.
- A machine that decides for a building reads ahead as whoever happens to use it, and so without the
  work only others can do. `GET /work` reads every piece whole for that reason.
- A component can't tell when something that was done with no signal arrived, only when it was done.
  A hold that is told again every minute once fell between a pick and its packing while they arrived,
  and undid what was done. `shipments` leaves them a moment now.
- A component names the shell its screens go on in its manifest, so a sign-in screen for two
  shells is built twice.

`acceptance/features/examples/distribution/` holds what it does.
