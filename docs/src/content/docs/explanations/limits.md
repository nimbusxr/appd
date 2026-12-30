---
title: Limits
description: The numbers that appd holds an application to, what it runs on, and what is not there yet.
---

appd is in beta and moves fast. This page is for looking things up.

## Numbers

| | By default | When you need more |
|---|---|---|
| Computing for one request | About a tenth of a second. Waiting does not count | [Set it](/references/composition/#limits) for the component |
| Memory for one component | 64 MB | [Set it](/references/composition/#limits) for the component |
| What a request carries | 4 MB | Put larger files into a store beside the application |
| Changes to one record | 600 to 1,600 a second | [Divide the work](/guides/records/#how-much-one-record-can-do) among more records |
| One [answer that goes on](/guides/live/) | Half an hour | Ask again, and it goes on |
| Such answers at once | 100 for a person, 4,000 for an application | [Set it](/references/composition/#answers-that-go-on) for the application |
| A device of yours without a connection | 7 days | `--offline-for`, when you [enroll it](/references/cli/#appd-enrol) |

## What it runs on

| | |
|---|---|
| Your own machine | [macOS, Linux, and Windows with WSL](/guides/install/) |
| Servers | A container image, for arm64 and x86_64 |
| Phones | iOS 17 or newer, Android 11 or newer |
| Browsers without a connection | Chrome 137, Firefox 153, Safari 27, or newer |
| Components | Rust, Go and Kotlin with an SDK. C, C++, Zig and AssemblyScript without one |

## Not there yet

- **Tables to join, and search.** A record is found by its id. A component keeps the lists you need, and [events](/guides/events/) bring what happened to a database that is made for the rest.
- **Files and pictures sent through a component.** What it is sent has to be text.
- **A map on Android and on the web, and the scanner in Safari and Firefox.** Your component's [`fallback`](/guides/device/) is shown there.
- **Moving an application** from one group of servers to another.
- **Events from an application in two regions.** In one region they are there.

Is something in your way? [Tell us](https://github.com/nimbusxr/appd/issues).
