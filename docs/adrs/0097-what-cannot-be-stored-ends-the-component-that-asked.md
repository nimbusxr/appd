# ADR 97: What cannot be stored ends the component that asked for it

Status: accepted

**In the context of** components that keep what lasts in entities, and can store something only while one of these
handles a request,
**facing** that a component that stored something anywhere else was refused, that its SDK said nothing of the refusal,
and that it went on and told somebody that the thing was kept, when it was nowhere; and that a device whose disk was
full did the same with whatever did not fit,
**we decided for** ending the component there: its host answers it nothing more, and whoever called it is told what was
not stored and why; and for a device that stores a change whole or not at all, also where only a part of it could not be
written,
**and neglected** an error that each SDK hands back (one that nobody looks at is the same mistake again, and every
language has its own way not to look), refusing such a component when it is published (nobody can tell from a module
when it will ask for what), and letting a component keep something of its own beside its entities (that would be
nobody's once the component is replaced),
**to achieve** that nobody is told a thing is kept that is not, whatever language a component is written in and wherever
it runs,
**accepting** that the request comes to nothing, and that at the origin what the component had given to other entities
before its mistake stays, as with any component that fails halfway,
**because** a request that fails is asked again, and one that is believed and was not kept is found out when it is too
late.

## Detail

- **Where it is.** Both hosts have it where a component's questions are answered: `run` in
  `framework/host/src/shim.js.txt` for the origin, `Call::asked` in `framework/edge/src/runtime.rs` for a node, on a device,
  in a browser and on an edge server. A component is ended by what it is refused of an entity's state, and by nothing
  else: another component that is not there, or that says no, is still for it to make something of.
- **What it is told**: `nothing is stored outside an entity: "state.put" is there only while an entity of this component
  handles a request`. It goes for reading as well: a component that looks in the wrong place was told that there is
  nothing. One that does it while it starts does not start, and `appd status` says why.
- **A device's disk.** What is written for one change is one transaction (`Db::whole`). A write that failed in it was
  passed over, on the reckoning that storing the whole would fail too; and it does, as long as the disk has room for
  nothing. What was too large for the room there was got lost by itself, and the rest was stored. Now the first write
  that fails gives up the whole, and nothing after it is tried: SQLite may have given up the transaction already, and
  would store what follows by itself. The same goes for a copy the origin sends: it is taken whole, or the old one stays.
- **A browser** had it: what changed is written down before anybody hears of it, and where that fails the node starts
  again from what was written before (ADR 83).
- **What shows it**: `acceptance/features/appd/durable-state/astray.feature` (`astray` makes the mistake on purpose, at the
  origin, on a device with no connection, and while it starts), and
  `what_cannot_be_written_leaves_nothing_of_what_it_belongs_to` in `framework/edge/src/store.rs`. Tried once by hand on a disk
  of 6 MB, filled to the last block: changes of 300 bytes, 200 KB and 3 MB were refused with `database or disk is
  full`, what was there before was there after, and with room again the next change was stored and reached the origin.
