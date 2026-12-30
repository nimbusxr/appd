# Components that exist only for the tests

No application uses any of these. The real ones are in `examples/*/components`.

**These misbehave on purpose**, so that a test can show what appd does about it:

| | |
|---|---|
| `faulty` | Fails halfway through starting. appd has to undo what it had already added |
| `slow` | Takes seconds to start, so that a test can do something meanwhile |
| `squatter` | Claims an address or a capability that belongs to another component |
| `greedy` | Never stops computing, asks for ever more memory, or asks its host the same thing for ever |
| `greedy-kotlin` | The same, in the ways only a language like Kotlin has |
| `astray` | Saves something where nothing can be saved, and tells people it is saved |
| `greeter` | Says who people are, and breaks down when it is asked about some of them. A guest can say goodbye, which ends their session. Where it is told to, it makes a visitor of whoever has none. For what is on a card it asks itself |
| `hoarder` | Counts in a variable of its own how often it was asked, and answers with that |

**These are as plain as can be**, so that a test shows one thing and no shop gets in the way:

| | |
|---|---|
| `noticeboard`, `pinner` | One is a board, the other pins notes to it: how two components plug into each other. In 2.0.0 only the manifest is another: a board that whoever needs the first one cannot use, and a pinner that needs the second |
| `bundle` | Made only of other components |
| `placard` | Puts screens and panels on a shell. 1.1.0 is 1.0.0 under another number |
| `guestbook` | Is signed by whoever is at its screen: what they hear of what they pressed, and in which order it is done |
| `blackboard` | A screen in the SDK's own blocks, whose page says what is on it, and which changes: a card shows what somebody chose, and once it is wiped a part no app has is in the place of a text |
| `curtain` | What goes along with a finger, and with how far somebody scrolled: a sheet, a question, rows that are swiped, cards, a long page, a line one slides along; and a view in three dimensions and what a camera reads, beside a piece that the app has not got; and two things that need the device's owner. Each in the SDK's own blocks, on a screen of its own |
| `locker` | A locker with an umbrella in it, which somebody else may empty where whose it is agreed to that on their own device: what a device signs, and what the one that reads it shows |
| `toll` | A bridge whose toll is paid at an office outside: a press that takes somebody to another address, and what they come back with |
| `doorkeeper` | Answers whether a condition holds, yes or no |
| `chain-letter` | Passes a letter from desk to desk: requests that come back to where they are, and two that go opposite ways |
| `lender` | Lends books and refuses some, to a desk that asks it (`lending-desk`): what becomes of a refusal between two components |
| `two-steps` | Changes two things with a wait between them, so that a test can interrupt it halfway |
| `tickets` | Gives out numbered tickets that say what the composition says at the time, and waits before and after it makes one: what a change goes by whose host dies while the application is changed |
| `dominoes` | A row of them. Tipping the first is all that anybody does (or a hundred in one moment): what runs after a record was changed, and what somebody hears who watches. `patient-dominoes` (another manifest of it) leaves what runs to the origin |
| `turns` | Hands out turns. No two people may ever get the same one, whatever is cut off |
| `heartbeat` | Is run every so often, and writes down that it was |
| `lookout` | Asks a system outside whatever it is told to, with a method too, or is connected to one, says it there or signs in. `roaming-lookout` (another manifest of it) is given to devices and servers too, keeps a note of what it heard under a name that can be taken once, and is sent on errands: it asks, and notes what it heard, after whoever sent it has their answer |
| `borrower` | Asks appd for a shell's assistant tools, in the name of whoever asks it |
| `cloakroom` | Keeps what people leave until they take it, or for three seconds: what becomes of a record. Breaks down over the things it is told to, or once they hang there and are to be taken down again. A record says which version looks after it (`?by=now`). In 2.0.0, 2.1.0 and 3.0.0 only the manifest is another: which form its hooks are stored in, and which it says it can read. `shared-cloakroom` has one whose copies are merged |

One folder may hold several: `component.json` is the plain one, and `component.<which>.json` the same code under
another name with other rights.
