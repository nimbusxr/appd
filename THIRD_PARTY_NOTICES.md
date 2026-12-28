# Third-party notices

appd is licensed under the Apache License, Version 2.0 (see `LICENSE`). It includes the third-party material listed below,
which remains under its own license. What it is built with or runs beside, and what is fetched when it is installed (npm
packages, crates, Go modules, Gradle and CocoaPods libraries), is not in this repository; each keeps its own license.

A release of appd has workerd, esbuild, React and the crates of the program in it, among them serde-saphyr and notify. Each download
names all of them, with their licenses, in its `THIRD_PARTY_LICENSES.txt`, which `framework/cli/release.mjs` makes.

## workerd

- Source: https://github.com/cloudflare/workerd
- License: Apache-2.0, Copyright Cloudflare, Inc. and contributors
- `framework/relay/workerd/followers.patch` changes files of workerd, and so has lines of it. It is applied when a server's
  image is built, which then contains workerd as we changed it.

## celld

- Version 0.6.3, Apache-2.0
- The rules by which followers confirm a save (`framework/relay/src/rules.rs`, `framework/relay/workerd/followers.rs`) are those
  of celld, written anew. No file of it is here.

## Apache Kafka

- Source: https://github.com/apache/kafka
- License: Apache-2.0, Copyright The Apache Software Foundation
- `examples/kafka/protocol/src/messages.rs` has the fields of Kafka's messages under Kafka's own names, from its message definitions.
  Apache Kafka is a trademark of the Apache Software Foundation, which has nothing to do with this example.

## Typefaces

All under the SIL Open Font License 1.1, whose text is beside the files.

- Instrument Sans, Copyright 2022 The Instrument Sans Project Authors: `docs/src/fonts/`
- DM Mono, Copyright 2020 The DM Mono Project Authors: `docs/src/fonts/`
- B612, Copyright 2012 The B612 Project Authors: `examples/mission/web/fonts/`

## Photos

The photos in `examples/omnichannel/media/` are CC0. Who took each, and where it is from, is in
`examples/omnichannel/media/credits.json`.
