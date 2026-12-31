# Architectural decision records

One file for each decision, numbered in the order they were made. Each opens with a
Y-statement, one sentence in a fixed form, and keeps what else is worth knowing under
`## Detail`.

```markdown
# ADR 20: The decision, as a statement

Status: accepted

**In the context of** the situation or use case,
**facing** the concern that forces a choice,
**we decided for** the option taken
**and neglected** the options not taken,
**to achieve** what the choice is for,
**accepting** what it costs,
**because** the reason this trade is the right one.

## Detail

Whatever a reader needs beyond the sentence: specifics, consequences, numbers.
```

To add one: take the next number, name the file `NNNN-the-decision-in-a-few-words.md`, and
add a row here. A decision that replaces another says so in both (`Status: superseded by
ADR n`, `Status: accepted, supersedes ADR n`); a record is not deleted or renumbered.

| | Decision | Status |
|---|---|---|
| 1 | [workerd is the substrate; components are WebAssembly only](0001-workerd-substrate-wasm-only-components.md) | accepted |
| 2 | [The engine is Rust, separate from the host, and stateless](0002-engine-is-rust-separate-and-stateless.md) | accepted; it keeps the state between two questions since 95 |
| 3 | [The component boundary is a message, not an object model](0003-component-boundary-is-a-message.md) | accepted |
| 4 | [Effects are owned data rows](0004-effects-are-owned-data-rows.md) | accepted |
| 5 | [Providers define their extension contract](0005-providers-define-their-extension-contract.md) | accepted |
| 6 | [Activation is structural only](0006-activation-is-structural-only.md) | accepted |
| 7 | [Conflicts are rejected](0007-conflicts-are-rejected.md) | accepted |
| 8 | [Scopes are realms](0008-scopes-are-realms.md) | accepted |
| 9 | [Lifecycle policy is "drain", driven by business obligations](0009-drain-driven-by-business-obligations.md) | accepted |
| 10 | [Store pickup lives in the store's scope](0010-store-pickup-lives-in-the-stores-scope.md) | accepted |
| 11 | [Publication is atomic and only when settled](0011-publication-is-atomic-and-only-when-settled.md) | accepted; that every request asks is superseded by 98 |
| 12 | [Entities are fenced by episode number](0012-entities-are-fenced-by-episode-number.md) | accepted |
| 13 | [Every step is persisted before the next](0013-every-step-is-persisted-before-the-next.md) | accepted; that the next one waits is superseded by 95 |
| 14 | [A failed activation is not retried against the same environment](0014-failed-activation-is-not-retried-blindly.md) | accepted; one that is late or out of reach: 95 |
| 15 | [Acceptance tests are black-box (axx)](0015-acceptance-tests-are-black-box.md) | accepted |
| 16 | [A variant is a sibling fiber; which one a request reaches is decided per request](0016-variant-is-a-sibling-fiber.md) | accepted |
| 17 | [A screen is a capability, and a panel is a registration](0017-screen-is-a-capability-panel-is-a-registration.md) | accepted; who draws it: 84; one object for who is watching: superseded by 99 |
| 18 | [Who is asking is a capability too, and it is decided where the request enters](0018-identity-is-a-capability-decided-at-entry.md) | accepted |
| 19 | [Place is part of what a request is, not of what is installed](0019-place-is-part-of-the-request.md) | accepted |
| 20 | [The edge has a host of its own, in Rust, and it is one host for a store and a phone](0020-a-second-host-for-the-edge-in-rust.md) | accepted; its interpreter superseded by 55, and a browser is a device too since 83 |
| 21 | [Where a component runs besides the origin needs both its team and the operator to say so](0021-placement-needs-the-team-and-the-operator.md) | superseded by 74 |
| 22 | [A secret is named in configuration and resolved only at the origin](0022-secrets-are-named-and-stay-at-the-origin.md) | accepted; a server with a key of its own: 157; one that is changed: 160 |
| 23 | [A node never activates anything: it is sent the published composition and runs it](0023-a-node-never-activates.md) | accepted |
| 24 | [What a node sends back is the requests people made, not state and not capability calls](0024-the-unit-of-sync-is-the-request.md) | accepted; in which order: 51 |
| 25 | [A node holds a copy of what its own reads touch, where the data's team allows](0025-a-node-copies-what-its-reads-touch.md) | accepted; what is asked for each time: 52; conditions on `copy`: 75; what a change wrote: 155 |
| 26 | [Who someone is offline is believed for now and decided again by the origin; what it refuses is kept as a claim](0026-identity-offline-is-re-evaluated-and-refusals-are-claims.md) | accepted |
| 27 | [A store's node may begin records, and the origin makes them with the same ids](0027-a-stores-node-may-begin-records-and-its-ids-are-kept.md) | accepted; conditions on `begin`: 75 |
| 28 | [What runs is signed by its team, and which teams are trusted is the operator's signed word](0028-what-runs-is-signed-and-trust-is-the-operators.md) | accepted |
| 29 | [Tree and mesh are both allowed, chosen for each kind of record](0029-tree-and-mesh-by-kind.md) | accepted |
| 30 | [What a host decides is one Rust crate, and both hosts run it](0030-what-a-host-decides-is-one-rust-core.md) | accepted |
| 31 | [A record settled by merge says how each key merges, and the host does the merging](0031-a-record-settled-by-merge-declares-how-and-the-host-merges.md) | accepted |
| 32 | [A sequence is the host's, and a store's node is leased blocks of it](0032-numbers-are-leased-in-blocks.md) | accepted |
| 33 | [Any node may carry another's requests to the origin, sealed, and is trusted with nothing](0033-a-node-carries-anothers-requests-sealed.md) | accepted |
| 34 | [What a request was given where it ran is kept by who was given it](0034-what-a-request-was-given-is-kept-by-who-was-given-it.md) | accepted |
| 35 | [Who someone is can be shown by a code, for one request they agree to](0035-who-someone-is-is-shown-by-code-for-one-request.md) | accepted; the sentence they read, and the way across: 140 |
| 36 | [Away from the origin a route may need the person there, and a refund is owed, not made](0036-a-route-may-need-the-person-there-and-a-refund-is-owed.md) | accepted |
| 37 | [An account counts only for components that have to do with its scope](0037-an-account-counts-only-where-its-scope-has-to-do.md) | accepted |
| 38 | [The origin runs in cells, each a workerd cluster at home in one region](0038-the-origin-runs-in-cells.md) | accepted; what a cell writes to: 56; where a request goes: 100; how one leaves: 107 |
| 39 | [Where a cell is at home is written in DNS, agreed by two of three places, and held on a lease](0039-where-a-cell-is-at-home-is-in-dns-and-held-on-a-lease.md) | superseded by 43 |
| 40 | [A cell is copied to the other region in whole moments](0040-a-cell-is-copied-in-whole-moments.md) | superseded by 43 |
| 41 | [A change has a key, happens once, and is finished if it was begun](0041-a-change-has-a-key-and-happens-once.md) | accepted; one ledger: superseded by 99; how long an answer is kept: by 104 |
| 42 | [A run that cannot reach something stops, and undoes nothing](0042-a-run-that-loses-contact-stops.md) | accepted |
| 43 | [A cell's write is done when three of five machines, in more than one region, have it](0043-a-write-is-done-when-three-places-could-go-on-with-it.md) | superseded by 56 |
| 44 | [The machine with the stores may not lead, and what only it has left is had from it](0044-what-only-the-stores-machine-has-is-had-from-it.md) | superseded by 56 |
| 45 | [The work goes back to a cell's home by itself](0045-the-work-goes-home-by-itself.md) | superseded by 56 |
| 46 | [A run's clock and ids follow from what was kept when it began](0046-a-runs-clock-and-ids-follow-from-how-it-began.md) | accepted |
| 47 | [An entity's operations do not wait for each other's saves](0047-an-entitys-operations-do-not-wait-for-each-others-disk.md) | accepted |
| 48 | [What a request counted is stored with the count, and a store's count ends the origin's](0048-what-a-request-counted-is-stored-with-the-count.md) | accepted |
| 49 | [Not having heard is not a no](0049-not-having-heard-is-not-a-no.md) | accepted |
| 50 | [A store waits four seconds for the origin, and goes on deciding until the origin knows everything it did](0050-a-store-waits-four-seconds-and-a-change-is-made-by-one-at-a-time.md) | accepted; whether the origin can be told is another question since 151 |
| 51 | [What waited at a node is sent side by side, each after what it has to do with](0051-what-waited-is-sent-side-by-side.md) | accepted; several in one request since 151 |
| 52 | [A store's machine asks for copies of what may have changed, not of all it holds](0052-a-store-asks-for-what-may-have-changed.md) | accepted |
| 53 | [What is done outside is asked under a name that follows from the request, and each component says how to undo what it did](0053-what-is-done-outside-has-a-name-and-an-undoing.md) | accepted; who asks: 157 |
| 54 | [A component may be written in any language: what its libraries expect of a system is joined to it](0054-a-component-in-any-language-finds-a-system-that-is-ours.md) | accepted |
| 55 | [The edge host runs components on wasmtime, compiled where it may, interpreted where it must](0055-the-edge-runs-components-on-wasmtime.md) | accepted |
| 56 | [What an object writes goes to S3, and to followers first when S3 is too slow to wait for](0056-durable-objects-on-s3-with-followers.md) | accepted; threads: 100; an object that wakes: 110 |
| 57 | [What is signed or sealed is signed or sealed twice, the old way and one that a quantum computer does not break](0057-signatures-and-seals-carry-two-schemes.md) | accepted, in part |
| 58 | [The records a request will make are opened before it gets to them](0058-records-a-request-will-make-are-opened-before-it-gets-to-them.md) | accepted |
| 59 | [A host unloads the components it has not used for longest](0059-a-host-unloads-the-components-it-has-not-used.md) | accepted |
| 60 | [One isolate runs one build of a component, for every application that uses it](0060-one-isolate-runs-one-build-of-a-component-for-everyone.md) | accepted; how a component reaches the host is superseded by 102 |
| 61 | [A component offers tools to any assistant: a tool is one of its routes, described](0061-a-component-offers-tools-to-any-assistant.md) | accepted |
| 62 | [An outside assistant is let in by the person, with a token for one address that appd signs](0062-an-outside-assistant-is-let-in-by-the-person.md) | accepted; what an assistant has is kept as 109 says |
| 63 | [Two people find each other by their devices' word, only while one is on the way](0063-two-people-find-each-other-by-their-devices-word.md) | accepted |
| 64 | [The application's own assistant is a component that is handed a shell's tools, looks with them as the person, and never presses one](0064-the-applications-own-assistant-uses-its-tools-as-the-person.md) | accepted |
| 65 | [An entry that has one owner is claimed in the manifest, and a second claimant is refused as a second claimant of an address is](0065-an-entry-with-one-owner-is-claimed-like-an-address.md) | accepted |
| 66 | [An entry can refer to another entry, and waits while that one is not there](0066-an-entry-can-refer-to-another-and-waits-for-it.md) | accepted |
| 67 | [A route can be everything under an address](0067-a-route-can-be-everything-under-an-address.md) | accepted |
| 68 | [A capability says which contracts it implements](0068-a-capability-says-which-contracts-it-implements.md) | accepted |
| 69 | [How components are connected is something appd answers](0069-the-wiring-is-something-appd-answers.md) | accepted |
| 70 | [A manifest names what it provides after the name its component is installed under](0070-a-manifest-names-things-after-what-its-component-is-installed-as.md) | accepted |
| 71 | [A route is told the form of answer its asker takes](0071-a-route-is-told-the-form-of-answer-its-asker-takes.md) | accepted |
| 72 | [Screens are a contract a shell keeps](0072-screens-are-a-contract-a-shell-keeps.md) | accepted; who draws a page: 84 |
| 73 | [What is embedded where can be asked](0073-what-is-embedded-where-can-be-asked.md) | accepted |
| 74 | [appd knows who a node is, and never where it is](0074-appd-knows-who-a-node-is-and-never-where.md) | superseded by 75; superseded 21 |
| 75 | [A component names a condition, and another component answers it](0075-a-component-names-a-condition-and-another-answers-it.md) | accepted; supersedes 74 |
| 76 | [What is counted is counted once, and knows which version of everything the person had](0076-what-is-counted-is-counted-once-and-knows-what-was-split.md) | accepted |
| 77 | [An application lets a component of another look at its releases and steer them, and nobody is handed a key](0077-an-application-lets-a-component-of-another-steer-it.md) | accepted |
| 78 | [A component says what of it is run every so often, and the composition is the schedule](0078-a-component-says-what-of-it-is-run-every-so-often.md) | accepted |
| 79 | [The operator says which node another asks before the origin, and that one decides while the origin is out of reach](0079-a-node-asks-another-node-before-the-origin.md) | accepted |
| 80 | [An edge server runs workerd, a device runs our Rust host, and the highest one you can reach decides](0080-an-edge-server-runs-workerd-and-the-highest-one-you-reach-decides.md) | accepted; how: 87 |
| 81 | [Servers take one container image, and an application is released to the cloud only](0081-servers-take-an-image-and-components-go-to-the-cloud-only.md) | accepted; a server with its own disk is superseded by 111 |
| 82 | [How long an answer took is measured by whoever gave it, in steps that are the same everywhere](0082-how-long-an-answer-took-is-measured-by-whoever-gave-it.md) | accepted |
| 83 | [A browser is a device, and runs the same device host](0083-a-browser-is-a-device-and-runs-the-same-host.md) | accepted |
| 84 | [Components say what is on a screen, and UI libraries only draw it](0084-components-say-what-is-on-a-screen-and-ui-libraries-only-draw-it.md) | accepted; what people type is a view's since 117 |
| 85 | [Components are written in Rust, Go or Kotlin, with an SDK that says the same in each](0085-an-sdk-in-rust-go-and-kotlin-that-says-the-same.md) | accepted |
| 86 | [An application may let another see whether its machines are heard, scope by scope](0086-an-application-may-let-another-see-whether-its-machines-are-heard.md) | accepted |
| 87 | [An edge server runs the device's own host inside workerd, and three of them are one node](0087-an-edge-server-runs-the-device-host-inside-workerd.md) | accepted; a server with its own disk is superseded by 111 |
| 88 | [A host is managed with keys, at a port of its own](0088-a-host-is-managed-with-keys-at-a-port-of-its-own.md) | accepted; an operator's key is added and taken away while the host runs: 160 |
| 89 | [A component's own code counts what it takes, and it is ended where that is too much](0089-a-component-counts-what-it-takes.md) | accepted; that everybody waits for one that was given more is superseded by 148 |
| 90 | [A server's process has only what it needs of its system, and may be put in gVisor](0090-a-servers-process-has-only-what-it-needs.md) | accepted |
| 91 | [Your own device is back when the origin knows what you did on it](0091-your-own-device-tells-the-origin-first.md) | accepted |
| 92 | [A host takes in so much of a request, and no more](0092-a-host-takes-in-so-much-of-a-request.md) | accepted |
| 93 | [Only the app itself uses the node it carries](0093-only-the-app-itself-uses-the-node-it-carries.md) | accepted |
| 94 | [A browser runs nothing that a component answers](0094-a-browser-runs-nothing-that-a-component-answers.md) | accepted |
| 95 | [The components of an application activate side by side, and nobody waits for a step](0095-components-activate-side-by-side-and-nobody-waits-for-a-step.md) | accepted |
| 96 | [Three folders ship, and know nothing of the others](0096-three-folders-ship-and-know-nothing-of-the-others.md) | accepted |
| 97 | [What cannot be stored ends the component that asked for it](0097-what-cannot-be-stored-ends-the-component-that-asked.md) | accepted |
| 98 | [What everybody goes by is promised to stay so for a moment, and nobody asks each time](0098-what-everybody-goes-by-is-promised-to-stay-so.md) | accepted; how soon another may decide: 103 |
| 99 | [What every change or every screen passes by is in parts](0099-what-everything-passes-by-is-in-parts.md) | accepted |
| 100 | [An instance of appd uses every core, and more instances come after that](0100-an-instance-uses-every-core.md) | accepted |
| 101 | [Whoever is turned away comes back at a time of their own, and later where there is too much to do](0101-whoever-is-turned-away-comes-back-at-a-time-of-their-own.md) | accepted |
| 102 | [A call between components costs little, because nothing is made or decided twice](0102-a-call-between-components-costs-little.md) | accepted |
| 103 | [Whoever saw a process end signs it out, and nobody waits for its lease](0103-whoever-saw-a-process-end-signs-it-out.md) | accepted |
| 104 | [After a day a few bytes are left of a change: which it was, what it asked for, and how it ended](0104-after-a-day-a-few-bytes-are-left-of-a-change.md) | accepted |
| 105 | [A record goes when nothing is in it any more, or when its time is over](0105-a-record-goes-when-nothing-is-in-it-or-its-time-is-over.md) | accepted |
| 106 | [What was said is said again once everything behind it was asked again](0106-what-was-said-is-said-again-once-everything-behind-it-was-asked-again.md) | accepted; in an app on a phone too: 138 |
| 107 | [An instance that leaves ends like one that crashed](0107-an-instance-that-leaves-ends-like-one-that-crashed.md) | accepted; the registry kept open: replaced by 109 |
| 108 | [The cloud that tests break is one Compose file, and a scenario is written in its steps](0108-the-cloud-that-tests-break-is-one-compose-file.md) | accepted; what becomes of a cloud that was lent is superseded by 136 |
| 109 | [Every build has an object of its own, and so has each person with assistants](0109-every-build-has-an-object-of-its-own-and-so-has-each-person-with-assistants.md) | accepted; that builds are objects is superseded by 112 |
| 110 | [An object that wakes does not wait for the bucket](0110-an-object-that-wakes-does-not-wait-for-the-bucket.md) | superseded by 114 |
| 111 | [One server in a building has a store too](0111-one-server-in-a-building-has-a-store-too.md) | accepted |
| 112 | [What was released is a file in the bucket](0112-what-was-released-is-a-file-in-the-bucket.md) | accepted |
| 113 | [An application is written in a folder of its own, and has versions once it is released](0113-an-application-is-written-in-a-folder-of-its-own-and-has-versions-once-it-is-released.md) | accepted |
| 114 | [One alarm does for all the changes of an application, and workerd is left as it is](0114-one-alarm-does-for-all-the-changes-of-an-application-and-workerd-is-left-as-it-is.md) | accepted |
| 115 | [A component may be connected to a system that does not speak HTTP](0115-a-component-may-be-connected-to-a-system-that-does-not-speak-http.md) | accepted |
| 116 | [What has to follow a change is run by the record that changed](0116-what-has-to-follow-a-change-is-run-by-the-record-that-changed.md) | accepted |
| 117 | [Whoever presses a button hears what came of it, and an SDK keeps nothing that a UI library keeps itself](0117-whoever-presses-a-button-hears-what-came-of-it.md) | accepted, changes 84; what waits goes out together since 141 |
| 118 | [Only what appd answered is the origin's word](0118-only-what-appd-answered-is-the-origins-word.md) | accepted |
| 119 | [A request that comes back to a record it is in is refused, and of two that cross one gives way](0119-a-request-that-comes-back-to-a-record-is-refused-and-of-two-that-cross-one-gives-way.md) | accepted |
| 120 | [A version runs only where it can read all that may be stored](0120-a-version-runs-only-where-it-can-read-all-that-may-be-stored.md) | accepted |
| 121 | [A component signs in without being told the password](0121-a-component-signs-in-without-being-told-the-password.md) | accepted; who says what stands around a password: superseded by 152 |
| 122 | [What is registered says which release registered it](0122-what-is-registered-says-which-release-registered-it.md) | accepted |
| 123 | [The object that knows what open pages show sleeps while nothing happens](0123-the-object-that-knows-what-open-pages-show-sleeps-while-nothing-happens.md) | accepted |
| 124 | [An answer goes on by being asked for the rest](0124-an-answer-goes-on-by-being-asked-for-the-rest.md) | accepted |
| 125 | [The building blocks have one schema, and it is the SDK's](0125-the-building-blocks-have-one-schema-and-it-is-the-sdks.md) | proposed, a trial on a branch |
| 126 | [A component says how a system outside is asked, and hears whatever it answers](0126-a-component-says-how-a-system-outside-is-asked.md) | accepted |
| 127 | [A claim is carried out again as whoever made it, once what was wrong is put right](0127-a-claim-is-carried-out-again-as-whoever-made-it.md) | accepted |
| 128 | [A refusal says all it said through every component on its way](0128-a-refusal-says-all-it-said-through-every-component-on-its-way.md) | accepted, changes 117 |
| 129 | [A component draws in building blocks, and the app draws them as it runs](0129-a-component-draws-in-building-blocks-and-the-app-draws-them-as-it-runs.md) | proposed, a trial on a branch, adds to 84 |
| 130 | [What only looks may have a body, and is then a QUERY](0130-what-only-looks-may-have-a-body.md) | accepted |
| 131 | [One that was given another key does not start beside the others](0131-one-with-another-key-does-not-start-beside-the-others.md) | accepted |
| 132 | [A page says what it is about before any script runs, and a domain says which app opens its links](0132-a-page-says-what-it-is-about-and-a-domain-which-app-opens-it.md) | accepted |
| 133 | [An answer is one line, and a long one is packed for the way](0133-an-answer-is-one-line-and-a-long-one-is-packed.md) | accepted |
| 134 | [A change is tried anew only once its last try is undone, and nobody is known to be at it still](0134-a-change-is-tried-anew-only-once-its-last-try-is-undone.md) | accepted, adds to 53 |
| 135 | [A component says what happened, and whoever wants to know reads it in the log that is written anyway](0135-a-component-says-what-happened-and-who-wants-to-know-reads-the-log.md) | accepted |
| 136 | [A cloud that a test broke is mended, and lent to the next](0136-a-cloud-that-a-test-broke-is-mended-and-lent-again.md) | accepted, changes 108 |
| 137 | [A component may ask itself](0137-a-component-may-ask-itself.md) | accepted, adds to 106 |
| 138 | [What was said in an app on a phone is said again there too, to one person](0138-what-was-said-on-a-device-is-said-again-there-too.md) | accepted, adds to 106 |
| 139 | [A release that would stop what runs is refused](0139-a-release-that-would-stop-what-runs-is-refused.md) | accepted |
| 140 | [A press may be signed instead of sent, once somebody said yes to a sentence, and the sentence is signed with it](0140-a-press-may-be-signed-and-the-sentence-with-it.md) | accepted, adds to 35 |
| 141 | [What is pressed before an answer is there goes out in one request](0141-what-is-pressed-meanwhile-goes-out-in-one-request.md) | accepted, changes 117 |
| 142 | [The website and its videos are two buckets behind one address](0142-the-website-and-its-videos-are-two-buckets-behind-one-address.md) | accepted; the videos have an address of their own since 145 |
| 143 | [appd is one program, and everything of it is installed from GitHub](0143-appd-is-one-program-installed-from-github.md) | accepted |
| 144 | [An app may do everything by itself, with components that it fetches once and renews while it is used](0144-an-app-may-do-everything-by-itself-with-components-it-fetches-once.md) | a trial |
| 145 | [The videos have an address of their own, on a plan that never costs more](0145-the-videos-have-an-address-of-their-own-that-never-costs-more.md) | accepted, supersedes a part of 142 |
| 146 | [What people build with is named after nimbusxr, and comes from where its tools look](0146-what-people-build-with-is-named-after-nimbusxr-and-comes-from-where-its-tools-look.md) | accepted |
| 147 | [What is asked together is made of questions an older appd knows](0147-what-is-asked-together-is-made-of-questions-an-older-appd-knows.md) | accepted |
| 148 | [A component that was given more steps lets others go first while it computes](0148-a-component-that-was-given-more-lets-others-go-first.md) | accepted, supersedes a part of 89 |
| 149 | [A change goes by the composition it began in, for a minute](0149-a-change-goes-by-the-composition-it-began-in.md) | accepted, adds to 134 |
| 150 | [A press may take somebody to an address outside, and is sent with what they come back with](0150-a-press-may-take-somebody-to-an-address-outside.md) | accepted, adds to 117 |
| 151 | [A node tells the origin many changes in one request, and an origin that is slow is told as well](0151-a-node-tells-many-changes-at-once-and-a-slow-origin-too.md) | accepted, changes 50 and 51 |
| 152 | [The composition says how a system is told a password](0152-the-composition-says-how-a-system-is-told-a-password.md) | accepted, supersedes a part of 121 |
| 153 | [Whoever signs in has their screen with the answer that lets them in](0153-whoever-signs-in-has-their-screen-with-the-answer.md) | accepted, adds to 117 |
| 154 | [Hartwell's customers sign in at a provider outside, and the shop has no password of theirs](0154-hartwells-customers-sign-in-at-a-provider-outside.md) | accepted, replaces part of 89 |
| 155 | [A device has what a change wrote with the answer](0155-a-device-has-what-a-change-wrote-with-the-answer.md) | accepted, adds to 25 and 141 |
| 156 | [No key is in a composition, and none reaches a device](0156-no-key-is-in-a-composition-and-none-reaches-a-device.md) | accepted, adds to 22 and 53, changes 121; what a node is told besides the names: 157 |
| 157 | [A server in a building asks with a key of its own, a device asks what needs none, and the origin's keys stay there](0157-whoever-has-the-address-and-the-key-asks.md) | accepted, adds to 22 and 53, changes 156 |
| 158 | [A setting lives with whom it belongs to, and changes while appd runs](0158-a-setting-lives-with-whom-it-belongs-to-and-changes-while-appd-runs.md) | accepted |
| 159 | [What one place is told is in files that are read again when they change](0159-what-one-place-is-told-is-in-files-that-are-read-again.md) | accepted, changes 131 and 157 |
| 160 | [Who manages a host, which secret a component is given and what a building's server is for change while it runs](0160-who-manages-what-a-component-is-given-and-what-a-server-holds-change-while-it-runs.md) | accepted, changes 22 and 88, adds to 98 |
| 161 | [A helper beside workerd makes the connections that take a certificate, and is told with each what to connect with](0161-a-helper-makes-the-connections-that-take-a-certificate.md) | accepted, adds to 121, 156 and 157 |
| 162 | [A key that a system does not take is followed by the one before, and by the next that the composition names](0162-a-key-that-is-not-taken-is-followed-by-the-one-before.md) | accepted, adds to 157, 158 and 161 |
| 163 | [An application is given back as the file that makes it, and changed in an editor](0163-an-application-is-given-back-as-the-file-that-makes-it.md) | accepted, adds to 158 |
