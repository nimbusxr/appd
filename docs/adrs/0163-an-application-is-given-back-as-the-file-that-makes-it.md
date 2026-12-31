# ADR 163: An application is given back as the file that makes it, and changed in an editor

Status: accepted, adds to [ADR 158](0158-a-setting-lives-with-whom-it-belongs-to-and-changes-while-appd-runs.md)

**In the context of** operators who change an application that runs,
**facing** that `appd apply` wants a file, that the application may have been changed by commands since somebody wrote that file, and that whoever had no file had no way to one,
**we decided for** `appd get`, which prints the application as a file that `appd apply` takes, and `appd edit`, which opens that in an editor and applies it if nobody changed the application meanwhile
**and neglected** commands that set one value at a path, keeping the file that was applied last, and merging two changes,
**to achieve** that what runs can be read, changed and put into Git by anybody who may, without knowing what was done to it before,
**accepting** that comments and the order somebody gave the file are lost, and that the later of two people has to look again,
**because** the application itself is the only place that knows what it is made of, and people know this way of working from Kubernetes.

## Detail

- **`GET /_admin/apps/<app>/composition`** answers with the composition as somebody would write it: versions as `loans@1.0.0`, and nothing that is so anyway. Beside it stands a fingerprint of all that it says, its files under `/.well-known`
  included. The command writes the short form (`loans: 1.0.0`). A secret is there by its name, as it is in the composition: its value never leaves appd.
- **Whoever applies what was printed changes nothing.** 20,000 random compositions are written and read again in the command's tests, and the host's hold that such a change finds nothing to do.
- **`PUT …/composition?was=<fingerprint>`** is refused with 409 `CHANGED` where the application is no longer what the change was made to. It is decided in the application's supervisor, where one change is made after the other. Where the
  application is already what is asked for, it is not refused: whoever sends a change again after a lost answer is told that it is done.
- **An older appd** knows neither, and says so.
- **The editor** is `VISUAL` or `EDITOR`, else `vi`. It is given a file that only its owner can read. What cannot be read or is refused is opened again with the reason above it. What somebody wrote is thrown away only once it is applied, or
  if it changes nothing.
- **A team** may look at the composition as it may at the structure, and may not apply one.

### What we left out

- **A command for each value** (`appd key library/loans/texts …`). It would be a second way to say all that a composition says, and the file would still be what the next `apply` goes by.
- **Merging.** Two changes that do not touch the same line can still not go together, and only a person knows.

`features/appd/management/edit.feature` holds it.
