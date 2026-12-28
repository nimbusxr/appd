# ADR 78: A component says what of it is run every so often, and the composition is the schedule

Status: accepted

**In the context of** components that only run when somebody asks them something,
**facing** that nobody comes to ask about what did not happen (a shipment that never left, a job
begun and not finished), that several processes serve one application and a clock in each would
do everything several times, and that a device with no connection has to notice such things too,
**we decided for** a line in the manifest that says what is to be run, and how often:

```json
{ "name": "assurance", "every": { "Audit": "1m", "Compare": { "each": "1h", "offline": "never" } } }
```

The host runs that entrypoint as a change like any other, as nobody, under a name made of the
component, the entrypoint and which time it is,
**and neglected** a call with which a component sets itself an alarm (what is then due depends on
everything that ever happened, and outlives the component that set it), a timer in each process
(done as often as there are processes), and leaving it to something outside that calls a route
(another thing to run, with a key, that is not there when the connection is not),
**to achieve** that what is due follows from the composition and from nothing else: a component
that is gone has left nothing behind, and one that is there again goes on,
**accepting** that how often is the team's word and not the composition's, that the shortest is a
second and the longest a day, and one small write to the ledger each time,
**because** a change with a name of its own already happens once, is finished when what ran it
died, and can be undone. A clock then only has to say the name.

## Detail

- One Durable Object for each application, `Clock` (`framework/host/src/clock.ts`), holds what the last
  published composition says is due, and wakes for the next. The core says what that is
  (`due` in `framework/core/src/data.rs`).
- **Times that passed while nothing ran are not made up for.** After an hour away it is run once.
  A component looks at how things are, not at how often it should have been asked.
- **When in the interval** follows from the application's name, and is the same in every process, both regions and on every node (`turn` in
  `framework/core/src/data.rs`). The first time comes within one interval of the release. (Every interval once began with the full
  minute, for all applications at once. With eighty Kafka consoles in one cloud, whoever used another application waited up to 0.34
  seconds for a change in the seconds after it, and 0.13 with this.) What one application has run begins together, for an alarm is
  dear (ADR 114): five components with "1m" need one a minute, and with a second for each component they needed five.
- **It is run as nobody.** A component whose `when` asks for somebody is not there for it.
  A component that is split runs once, as itself.
- **With no connection**, an enrolled device the component is embedded on runs it itself, unless
  `"offline": "never"`. What it changed is kept and sent, like anything done there; a run that
  changed nothing is not. So several devices and the origin may each do it: what it writes has to
  come to the same thing (records settled by merge, or an id that follows from what was found).
  A person's own device never does.
- Its address, `/{app}/{scope}/_every/…`, is answered to nobody from outside, on the origin or on
  a device. The origin takes it from a device only if the operator enrolled that device for the
  scope.
- What has to follow a change of one record is run by that record (ADR 116), and not every so often.
- `acceptance/features/appd/clock/` holds all of this.
