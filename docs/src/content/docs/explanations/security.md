---
title: Security
description: How components are kept apart, what appd takes care of, and what is left to whoever builds or runs an application.
---

## The sandbox

Every component runs in V8, the engine that keeps the pages of the web apart in Chrome.

- **Its code is WebAssembly**, which reaches only the memory it was given. appd runs no JavaScript that a component's author wrote.
- **Each component has an isolate of its own.** It sees nothing of another component: not its memory, and not its records.
- **Nothing else is in there.** No files, no network and no clock. A component can only ask appd, through five functions, and appd gives it what its manifest and the composition say.
- **On a server there is a wall around all of that.** The process has only the files and the system calls it needs, and can start no other program.

If you want to run components that strangers wrote, put one more wall around the image: gVisor, with `runtimeClassName: gvisor` on Kubernetes or `--runtime=runsc` with Docker. The authors of workerd advise that for such code. Your application stays as it is, and a change takes about three times the processor time.

## What appd takes care of

The numbers are requirements of [OWASP ASVS 5.0](https://github.com/OWASP/ASVS/tree/v5.0.0/5.0/en), a public list of what a secure application has to do. For each one here there is at least one test, tagged with its number, which you can read and run. These are our own tests, and not an audit by somebody else.

### Requests and answers

- **An address is read once, before anything is decided about it**, and in the same way at the origin and on a device. One that cannot be read is refused. (1.1.1)
- **What a component says of a page stays text.** Its title and description are written so that none of it can become a tag or a script. (1.2.1)
- **A browser runs nothing of what a component answers.** It is told so with every answer, and not to guess what an answer is. Only the files of a web app may run scripts. (3.2.1, 3.4.4)
- **A browser is told to keep no answer of a component**, unless the component says for how long it may. (14.3.2)
- **No other site can show the application inside a page of its own.** (3.4.6)
- **A page of another site can do nothing in somebody's name.** Who is asking is said in a header, which such a page cannot send. A cookie counts for nothing. (3.5.1)

### Who may do what

- **A component with a condition runs only for those it holds for.** Your application answers the condition; no answer is a no. (8.2.1)
- **The origin decides, whatever a device says.** It asks every condition again before something that was done without a connection counts. (8.3.1)
- **What somebody may no longer do ends soon**: within three seconds at the origin, and on a device when it next connects. What was done there meanwhile does not count. (8.3.2)
- **A component of another application sees only what it was let see**, and not that there is more. (8.2.2)

### Releasing and managing

- **Every request to the management port is signed**: its method, address and content. One that was changed, sent twice, or signed more than a minute ago is not carried out. (4.1.5)
- **There is no password that never changes.** Operators, teams and other applications sign with a key; what cannot sign gets a token for an hour at most, checked every time. An instance that was told of no key is managed by nobody. (9.1.1, 9.2.1, 13.2.1)
- **An operator's key can be taken away while appd runs**, and opens nothing from then on, on any server. Only an operator can do that, or add another one, and it takes a signature: neither a team nor a token can. (8.2.1, 13.2.1)
- **A team can release versions of its own components in a composition.** It gives them no secret, no outside system and no more of the machine than an operator did. (13.2.2)
- **What a component installs reaches nothing that the component itself does not reach**: no secret and no outside system. It may be any component that was published and that the application trusts, also another team's, and it runs as part of the one that installed it. (13.2.2)
- **What was changed, by whose key, and what came of it is written down**, and so is whatever was refused. No configuration and no secret is in it. `appd asked` shows it. (16.2.1, 16.2.5, 16.3.2)

### Devices

- **A device speaks HTTPS and checks the certificate first.** Plain HTTP goes to its own machine only, unless it was started for development. (12.2.1, 12.3.2)
- **What a device asks another one in the building is sealed for that one**, and both prove who they are. (12.3.3, 12.3.5)
- **Somebody can agree to one request on their own device, for another one to do.** They are asked in a sentence, which is signed with the request, and the other device shows it. A request that differs, a second use and one that is too old are refused, all of it without a connection. (4.1.5)
- **No key of a system outside reaches a device.** It is told the address of what it may ask itself, the name of everything else, and never a key. A composition that would have it otherwise is refused. (13.3.2)
- **A component that names a key is copied only to a machine that you enrolled to ask the same systems by itself**, such as a server in a building. That one has a key you set there, and is not told of the origin's. (13.3.2)
- **What a system outside answered is believed only of a machine that you enrolled to ask it.** If any other device says that something was paid or printed, a person gets it to look at. (8.3.1)
- **Whoever signs out on a device of their own leaves nothing of theirs there.** What they did without a connection is sent first. (14.3.1)

### Assistants

These are programs that somebody lets in to act for them, over MCP.

- **A person is sent back only to an address the assistant has named before.** (10.4.1)
- **A code or a token for renewal is good once.** If one comes a second time, somebody has copied it, and the assistant is cut off. A code is worthless to somebody who only caught it. (10.4.2, 10.4.5, 10.4.6)
- **It ends after a year at the latest, and whoever let it in can end it at any time.** Its next request is refused. (10.4.8, 10.4.9)

### Too much of something

- **A component that computes without end or asks for ever more memory is stopped**, and its request with it. A request that is too large is refused while it is still arriving. The others go on. (15.2.2)
- **On a server, the process that runs components has only the files and system calls it needs.** It starts no other program and cannot take back any of these limits. That is how the image does it that is installed there; `appd serve` on your own machine does not. (15.2.5)

## What is left to you

### If you build an application

- **Signing in.** appd has no accounts. You write the component that says who somebody is, or take one from an example. It can send people to a sign-in service that you choose, on [a page outside](/guides/device/#take-somebody-to-a-page-elsewhere-and-back), and then you keep no passwords. An application without one believes the header `x-subject`, whoever sends it. Nothing slows down whoever tries one password after another.
- **Who may use what.** Put a condition (`when`) on each component that is not for everybody. appd checks what you say, and does not notice what you forgot.
- **What you take away at once.** A release ends nothing that is under way: what you change in a configuration, or take out, goes on for up to 60 seconds in changes that had begun. If you cannot wait, have a condition say no: within three seconds nothing begins any more, and nothing is taken up again.
- **Nothing changes on a `GET` or a `QUERY`.** appd does not check that yours keep to it.
- **Secrets are named, not written down.** Set them with `appd secret` and name them in the configuration. appd refuses a [key of another service](/guides/providers/) that is written out there, and what looks like one in the settings of a component that devices are given. It cannot see one in your code or in the files of a web app.
- **What a device may hold.** Whoever has the device can read the components on it and its copies of records, which appd does not encrypt. A phone keeps them encrypted until somebody unlocks it for the first time after it was switched on, and not after that. So allow a copy (`embed`, `copy`) only of what may be lost with the device. One that you enrolled keeps its copies when somebody signs out, because whoever comes next may have no connection.
- **A web app's scripts.** They run at your application's address, and can do what the person at the page can. Read a release of one as closely as any other code.
- **Who pressed the button, in another application.** If you let a component of another application steer yours, appd knows which component asks, and not which person used it. That is for the other application to check.
- **A short PIN protects little.** There are only 10,000 of four digits, and whoever has the files of a device can try them all in minutes.

### If you run appd

- **The certificate.** appd listens on plain HTTP. What stands in front of it needs a certificate, and should tell browsers never to come without.
- **The network between machines.** What they say to each other is not encrypted. Give them a network of their own. The same is true for the servers in a building, and their disks should be encrypted.
- **Too many requests.** How much each may take is limited. How many come is not, nor how many connections stay open: that is for what stands in front.
- **A name for each application.** All applications of one instance share an address, and a script of one web app can read what the browser keeps for another. Give each a name of its own.
- **The keys in a building.** What a [server there](/guides/servers/#a-server-in-a-building) asks a service with is in a file on it, which whoever has the machine can read. Give each building a key of its own, so that you can cancel one alone.
- **Your keys.** The one that `appd dev` and `appd serve` make is in the folder `.appd`, which Git leaves alone. Use another one for each installation, because neither a signature nor a token says which it was meant for. Whoever has an operator's key can do everything, from any machine. If somebody else got hold of one, [remove it](/guides/servers/#let-somebody-else-manage-it), and look at `appd operators` and `appd asked` for what they did with it.
- **Whom you trust.** What a trusted team signs is run. The limits are there for mistakes: a component that is slow on purpose can still hold up its process for most of a minute.
- **The log.** It goes to the output of the process. Collect it somewhere else.

## What to keep in mind

- **Whether a device is what it says.** appd knows a device by its key. Whether somebody changed the app on it, it cannot tell. That is why the origin decides everything again.
- **Everything else on the machine.** Where a device is a program with a port of its own, as in a building, any other program on that machine can talk to it, and cut it off. Inside an app, only the app can.
- **A building's server that somebody has taken over.** It can tell the people there anything. To the origin it is a device like any other, so the damage ends with what its scopes were given, and with what you let it ask: the keys in its file, and what it says the printer or the provider there answered.
- **Devices that exchange records with each other directly.** That goes over plain HTTP. What they do is signed, but shared counts can be read on the way.
- **What stays in memory.** An answer may stay in the memory of the process until nobody has asked for it for five minutes. It is given only to those who would have been given the same. An app on a phone keeps answers in its memory for one person, and they go as soon as that person signs out or somebody else uses it. Other devices keep none. How fast it comes can still tell somebody that another person looked at the same thing.
- **What a browser writes down by itself.** After somebody has signed out, the titles and addresses of the pages they were on are still in its history, and on its disk there is some of what they had there for working without a connection, until the browser tidies up. On a computer that people share each needs an account of their own.

## When a device is lost

Remove it with [`appd unenrol`](/references/cli/#appd-unenrol). From then on it is given nothing. When it next connects, it hands in what was waiting, which is kept for a person to look at, and deletes everything it had. If it never connects, it stops answering after seven days, or as long as `appd enrol --offline-for` said. It does not delete anything then.

Do two more things, because `unenrol` does neither: end the sessions of whoever used it, and change what they signed in with.

## Where a device keeps its key

- **On an iPhone or iPad** in the Keychain, for this app only and never in a backup.
- **On Android** in a file of the app, sealed with a key from the Android Keystore, and never in a backup.
- **On a computer** in a file that only the user who runs the device can read.
- **On the servers of a building** in the storage they share. Whoever has their disks can be that device until it is removed.

If the Keychain or the Keystore does not answer, the app starts no device and works with a connection only.

A phone's backup has neither who is signed in nor what the device copied. On a phone that it is restored to, nobody is signed in.

An app on a phone also keeps what it compiled from the components, so that it starts faster the next time. It runs that only if a seal made with this key says that the app wrote it, for this very component, and nobody changed it since. Otherwise it compiles the component again. On a computer and on the servers of a building nothing compiled is kept, because the key is in a file there.
