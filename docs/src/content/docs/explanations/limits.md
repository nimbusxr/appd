---
title: What appd does not do yet
description: What you would run into if you built or ran an application with appd today.
---

appd is in beta, and what it offers may still change. This page lists what you would run into, so that you find out here and not later. Numbers were measured on one developer's machine, where the cloud was a simulated one.

## Before you rely on it

- **Nobody uses it in production.** Nothing says that what you write for one version still works with the next.
- **It depends on experimental features of workerd**, in one fixed version. They may change.
- **It is not a safe place for code you do not trust.** Components are kept apart from each other by V8, inside one process. In a clone of appd's repository, `node framework/cli/gvisor.mjs serve` puts one more wall around that process, and not between the components in it.
- **Two apps have run on a real iPhone**, both made with SwiftUI. None has run on a real Android phone, and none made with Flutter or React Native on any real phone, only on simulators and emulators.
- **No app made with appd has been through a store's review.** [What the stores allow](/explanations/app-stores/) says what we read in their rules.
- **There is no appd for Windows**, and none for a Linux without glibc, such as Alpine. [Installing appd](/guides/install/) says what there is.

## Components

- **In one scope only one component can provide a capability.**
- **Two components that require each other never start**, not even where one of them lists the other as `optional`. appd says what each waits for, and not that they wait for each other.
- **There is no order among what components add to each other**: no chain of middleware, no priorities. If two want the same address, the second is refused.
- **A component cannot call others while it starts.** It can only add to what they offer.
- **It has 2,000 million steps for one request**, which is about a tenth of a second, and 64 MB. The [composition](/references/composition/#limits) can say otherwise. While one that was given more computes, the others are answered in between, except in a browser. Nobody is told that a component comes near its limit: the first sign is a request that fails.
- **A request carries 4 MB at most**, and so does the answer to one that changes something. A component gets what was sent in one piece, and not as it comes in. Larger files belong in a store beside the application. A component that keeps what strangers send it has to say itself how much that may be.
- **What is sent to a component has to be text.** Bytes that are none, such as a picture, do not arrive as they were.
- **An answer that [goes on](/guides/live/) ends after half an hour**, and sooner where a device on the way loses its connection or has it back. In a browser without a connection it ends with what there is. Somebody who leaves is noticed when the next thing is sent to them. In plain text that can take the half hour, and until then theirs still counts as one of the [100](/references/composition/#answers-that-go-on) they may have open.
- **Rust, Go and Kotlin have an SDK.** Small components were written in C, C++, Zig and AssemblyScript without one. C#, Swift and Python have not been tried.

## While you write

- **`appd dev` publishes what is in your files, and no older version.** A composition that names one, as you need for releasing to some people first, fails wherever that was never published. Keep it in another folder.
- **A crate that is not whole holds up the others of its Cargo workspace.** Cargo reads all of them before it builds one, and stops at a `Cargo.toml` without its `src/lib.rs`. `appd dev` names the file, and builds what waited once it is there. Write the `Cargo.toml` of a new component last.
- **A page that is open does not notice that you changed its files.** `appd dev` hands out the new ones. Load the page again.

## Screens

- **What needs the device comes with the app.** A new piece, or a new permission, takes a new release of it. Until people have that, they see the [`fallback`](/guides/device/).
- **The scanner reads nothing in Safari and Firefox**, which have no reader for codes, and **the map is for iPhone only**.
- **An app in Flutter or React Native goes on without a connection** in the iPhone Simulator and on Android with 64-bit ARM. Nobody has tried that on a real iPhone yet.
- **The page around the blocks is light**, if it is drawn by `@nimbusxr/appd-react`, whatever the device is set to.
- **Quick taps go one by one through a building's server.** Over a slow network, what somebody presses before an answer is there [goes out together](/explanations/how-it-works/#screens). A device that asks a building's server first hands it one after another.
- **A screen cannot show which button waits for a connection.** Whoever pressed is told when they press. After that, nothing on the screen says it.

## Data

- **There are no tables to join and no search.** A record is found by its id. A component that needs a list keeps one.
- **A record that everybody changes at the same moment holds them up**, because it does one thing at a time: about 600 changes a second to a single record in the simulated cloud, and 1,200 to 1,600 on one machine.
- **Somebody's own phone or browser does not run what follows a change.** What [`after`](/guides/after/) names is run when their change has reached the origin. A device that your operator enrolled, or the server of a building, runs it by itself while it is cut off.
- **Nobody is shown what runs after a change and keeps failing.** Each failure is a line in what appd writes, and `appd status` says nothing of it.
- **A new kind of record begins empty.** Nobody has a list of the records there are, so nothing can fill it from what was stored before.
- **A request cannot come back to a record it is still in.** If a loan asks a reader, and that reader asks the loan, the request is refused, and so is one where a record asks itself. [Let one ask the other](/guides/records/#a-second-decision-a-second-record), and never both ways.
- **Two requests can wait for each other**, if one asks a loan and then a reader, and the other one the same two the other way round. After two seconds one of them has to begin again.
- **Every published version stays.** Nothing deletes one that no application uses any more. `appd dev` keeps every build as well, until you start it with `--fresh`.

## Releases

- **A component that others call, or add to, cannot be given to some people first.** Only one that adds to others can. This leaves out many of those you would most like to release with care.
- **An audience limits only what is marked as an offer.** If the component that others add to marked nothing, `--percent` hides nothing, and nothing warns you.
- **Variants share their records.** appd checks that each says it can read what the other writes. Whether that is true is up to you.
- **What a version can read of what is stored, its manifest says**, and appd believes it. It looks into no code and into no record. So a [form](/guides/records/#storing-it-in-another-form) has to stay in `reads` even when the last record in it is long gone. And where one component installs another, that one is not refused: there is only a warning.
- **What a release would stop is worked out from the manifests**, [before anything changes](/guides/rollout/#what-a-release-may-not-stop). That a version fails when it starts, or that another version of a component no longer installs what the old one did, shows only once it runs.
- **Nothing widens or withdraws a release by itself.** You look at `appd counts` and `appd times`, and decide.
- **Making a variant the version for everybody starts it again.**
- **A changed secret** takes effect when the component, or appd itself, is next started.
- **A component that never says it is finished** can only be removed with `--force`, if its manifest says `drain`.

## Signing in

- **appd comes with no login.** You write the component that provides `identity`, or take one from an example. Without one, screens are shown to everybody alike, and a person is whoever the header `x-subject` says: nothing checks that.
- **A session that was ended works for three more seconds.** That is how long appd keeps the answer to who somebody is.

## Without a connection

- **A rule that stays behind stops what it is for.** If a component that is not on a device has added to one that is, the device refuses whatever would have to ask it. appd warns you when you apply the composition, and `appd embeds` shows it for each device.
- **A device has only what was read through it, or what the manifest told it to read ahead.** Everything else is missing when the connection goes, and says so.
- **What it shows is a guess until the origin has decided.** When the origin refuses something afterwards, the person is told, but what they saw was wrong, and something may have happened because of it. `appd claims` lists these cases. Settling one is up to people.
- **What a firewall never lets through waits for good.** The device tries it again, every minute at most, and its status says why. What may depend on it goes on without it after two minutes, and may be refused because of that.
- **A claim is carried out again only when somebody says so.** A component that is broken for more than two minutes makes a claim of each change that arrives from a device in that time. Once it is repaired, `appd claims <app> --again --component <name>` carries them out. Nothing does that by itself.
- **Records that settle by merging cannot refuse anything.** Two devices that cannot reach each other can both give away the last one.
- **Devices do not find each other.** There is no Bluetooth and no search of the local network: a device is told where others are.
- **A lost device is shut out when it next connects**, not before, and `appd unenrol` ends nobody's session. One that never connects stops answering after seven days, and keeps its files.
- **A browser** has to be Chrome 137, Firefox 153, Safari 27 or newer. It fetches about two megabytes more after the first visit, 1.3 on top of that for a component in Go, and sends what waits only while a page is open. Safari deletes what it keeps after seven days without a visit, unless the site is on the home screen. None of this was tried on a real phone.
- **On an iPhone components run five to ten times slower**, because iOS lets no app compile code while it runs. You notice it with Go (11 ms a request) and Kotlin (6 ms).

## On several machines

- **The fast way to save needs a change to workerd that is ours.** It has to be built again for each new version of workerd. Without it, everything runs in one region.
- **A machine or a region that is lost is a pause**, of up to half a minute, for what it was in charge of. In our tests no change that had been confirmed was lost.
- **What is released while one of two regions is gone** is only in the other one until that is back. `appd publish` says so. If the other region is lost too before then, release it again.
- **Machines talk to each other over plain HTTP.** They belong in a private network. What is asked of the management port is signed, but can be read on the way.
- **An application cannot move** from one group of machines to another. It is at home in one region, and people near another one reach it over that distance.
