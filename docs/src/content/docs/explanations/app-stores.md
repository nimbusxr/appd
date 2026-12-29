---
title: What the app stores allow
description: What Apple and Google say about apps that change after their release, what appd puts on a phone, and what to do where a store says no.
video:
  name: five-apps
  title: One page, five apps
  shows: A page of a book in the library, in a browser and beside it in four apps for phones, made with SwiftUI, Compose, Flutter and React Native. The code of one of them is shown, and no word in it is about books. Then the design team releases another version of the component that draws the covers. All five show the new cover, and no app was built for it.
---

With appd you release a component, and people see the change without a new version of the app. Apple and Google have rules about that. We read them on December 27, 2026. No app made with appd has been through a review yet, and the store decides, not we: read the rules yourself before you count on this page.

## What reaches a phone

Two different things do, and the rules treat them differently.

- **Screens are data.** A component answers with [building blocks](/references/blocks/) in JSON, as a web service would, and the app draws them. This is all that an app needs while it has a connection.
- **An embedded component is code.** If the app is made to [go on without a connection](/guides/offline/#in-an-app), the phone also gets the components whose manifests say [`embed`](/references/manifest/#embed), as WebAssembly. Your origin signs what it sends, and from the first time on the phone runs nothing that another has signed. Each component runs in a sandbox, with no way to the phone's files, its network or its system: it can only ask appd.

On an iPhone that code is interpreted. iOS does not let such an app make machine code while it runs, and appd does not try. On Android the app compiles it on the phone, for the same sandbox.

An app that is not made to go on without a connection downloads no code at all, whatever the manifests say. The apps in [the tutorial](/tutorials/screens/#on-a-phone) are of that kind, except the one in React Native, which is made to go on.

## Apple

The [license agreement](https://developer.apple.com/support/terms/apple-developer-program-license-agreement/) says in 3.3.1(B) that an app may not download executable code, and that interpreted code may be downloaded as long as it

- does not change what the app is for, compared with what you submitted and advertised,
- does not get around signing, the sandbox or another protection of the system,
- does not make a store for other apps out of an app in the App Store.

The [review guidelines](https://developer.apple.com/app-store/review/guidelines/#software-requirements) are stricter in their wording. Under 2.5.2, an app may not download code "which introduces or changes features or functionality of the app". And 3.3.1(C) of the agreement does not let an app unlock additional features by another way than Apple's own.

We read this so: correcting a component, changing how a screen looks or what is on it, or moving a rule is what the first of these allows. A library's app that suddenly sells train tickets is what the others forbid. Between the two it is for Apple to say, so **what is a new purpose for your app belongs in a new version of it**, with a description that says so.

## Google

Google's policy on [device and network abuse](https://support.google.com/googleplay/android-developer/answer/9888379) forbids downloading executable code from anywhere but Google Play. It leaves out code that runs in a virtual machine or an interpreter which gives only indirect access to Android's own functions. A component has no access to them at all.

## Where a store says no

You need not change the component for it. Say in the composition that it stays at the origin:

```yaml title="library/library.yaml"
application: library
components:
  loans:
    artifact: loans@1.0.0
    embed: false
```

The app then downloads no code for it. While it has a connection it shows the same screens, and without one that part of it is missing.

If only the devices of your own organization are to have it, name a [condition](/references/composition/#embed) there instead that holds for those alone. The component `registered-device`, which comes with appd, answers one: whether you have enrolled the device. Everybody else's phone then downloads nothing of `loans`, and yours go on without a connection.

An app may also bring its components along, so that it works before it ever had a connection. Newer versions of them then come from your origin, or only with a new version of the app if you say so. That is still a trial.
