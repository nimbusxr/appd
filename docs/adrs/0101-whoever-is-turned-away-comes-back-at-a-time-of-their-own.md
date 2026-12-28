# ADR 101: Whoever is turned away comes back at a time of their own, and later where there is too much to do

Status: accepted, adds to ADR 41 how what could not be reached is asked again

**In the context of** an object, an instance or a zone that is away for some seconds, and of people's apps, devices and our own
host, which all ask again until it is back,
**facing** that each of them waited just as long as the others before asking again, so that whoever was turned away
in one moment was back in one moment, and that an object that had said it has too much to do was asked again at once,
which is more of it,
**we decided for** waits that differ by chance, from half to one and a half times what is meant, wherever anything of ours asks
again; and for an answer of its own where there is too much to do: 503, `BUSY`, come back in five seconds. The host
does not ask again about that by itself, and an SDK waits at least that long and at most twice as long,
**and neglected** a queue in front of the object (the waiting is only somewhere else, and is lost with its process), waits that grow
and have no chance in them (those who were turned away together still come back together), and no asking again at all (a
person would see an error for something that is over in seconds),
**to achieve** that what has just come back is not brought down by those who waited for it,
**accepting** that somebody waits up to ten seconds for an object that has too much to do, and that one who is alone waits a
little longer now and then than they had to,
**because** the crowd that waits for something is the largest it will ever have in one moment.

## Detail

- **Which of the two it was** is said in one place (`framework/host/src/again.ts`): `away`, it could not be reached and nothing was done;
  `busy`, workerd says `overloaded`. It is still known after it went through a component, which hands on no more than the words.
- **To whom it is said.** Both answers carry `retry-after` and `x-appd-away`, so a device that may decide by itself does so
  meanwhile. A change that was taken on before its object was found to be busy is finished by the host (ADR 41), and whoever asked is told so.
- **The SDKs** (`again` in `sdk/web/src/index.ts`, `sdk/swift/Sources/Appd/Wire.swift` and `sdk/android/.../Wire.kt`) do it for changes,
  for parts of a page that are missing, and for the connection that says what has changed.
- Cloudflare recommends both: chance in the waits, and not to ask an object again that is overloaded
  (`docs/durable-objects.md`).

**How we know.** `framework/host/again.test.mjs`: of a thousand who were turned away together, fewer than 25 are back in any one
millisecond. `sdk/web/test/screen.test.mjs`: nobody asks before they were told they may.
