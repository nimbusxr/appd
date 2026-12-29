#!/bin/sh
# What a run needs made first: that no scenario finds an app from before, and the compositions that scenarios
# start from, as JSON (in compositions/, which is generated and not kept).
set -e
cd "$(dirname "$0")"
# The apps for the scenarios on phones are built by services of axx.yaml, which a run starts for the scenarios that need
# them. An old one is gone by then, so that none is ever used in the place of a new one. But a run starts nothing where
# services are running already (`axx up` keeps them, or another run has them), and what it needs is not said
# here: then all of it is made now, and so it is where axx does not say what is running. APPS_ARE_BUILT is for whoever built them for this very
# run, and starts none of these services (.github/workflows/android.yml).
if [ "${APPS_ARE_BUILT:-}" = true ]; then
  :
elif [ "$(axx env --json | mise exec -- node -p 'try { const { ok, data } = JSON.parse(require("fs").readFileSync(0)); ok && !data.services.length && !data.up?.length } catch { false }')" = true ]; then
  rm -rf ../examples/omnichannel/ios/build/Hartwell.app test-ios/build/Plain.app test-ios/build/Starter.app \
    ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk test-android/build/outputs/apk/debug/starter-debug.apk \
    test-flutter/build/app/outputs/flutter-apk/app-debug.apk test-flutter/build/ios/iphonesimulator/Runner.app \
    ../examples/library/react-native/android/app/build/outputs/apk/debug/app-debug.apk ../examples/library/react-native/ios/build/app/Build/Products/Release-iphonesimulator/Library.app
else
  sh ../examples/omnichannel/ios/build.sh
  sh test-ios/build.sh
  sh ../examples/omnichannel/android/build.sh
  sh test-android/build.sh
  if command -v flutter > /dev/null; then sh test-flutter/build.sh android; sh test-flutter/build.sh ios; fi
  if [ -d ../examples/library/react-native/node_modules/react-native ]; then sh ../examples/library/react-native/build.sh android; sh ../examples/library/react-native/build.sh ios; fi
  sh android-phone.sh
fi
# A run fetches React Native where it is not here yet, which nobody should learn from their disk.
[ -d ../examples/library/react-native/node_modules/react-native ] || echo "React Native is not here yet. A run of the scenarios tagged @react-native fetches it, which takes about 2 GB of the disk for Android and as much again for the iPhone. A run without them: axx run --tags 'not @react-native'" >&2
# The shop's photos in three widths, for the bucket that a run starts (compose.yaml). Only what is not there yet is made.
mise exec -- node ../examples/omnichannel/media.mjs make
mkdir -p compositions
../framework/cli/appd composition ../examples/omnichannel/compositions/retail.yaml > compositions/retail.json
# The distribution centers (features/examples/distribution), composed by scenes/floor.mjs.
../framework/cli/appd composition ../examples/distribution/compositions/distribution.yaml > compositions/distribution.json
# Mission control (features/examples/mission), composed by scenes/mission.mjs beside a shop it watches.
../framework/cli/appd composition ../examples/mission/compositions/mission.yaml > compositions/mission.json
# The console for Kafka (features/examples/kafka), for the small Kafka that its scenarios break.
../framework/cli/appd composition kafka/level.yaml > compositions/level.json
# The small Kubernetes (features/examples/kubernetes), with machines that only say that they run something.
../framework/cli/appd composition ../examples/kubernetes/compositions/hollow.yaml > compositions/hollow.json
# The film (demos/appd.demo.feature): the whole store, as retail.yaml has it, and Ada's
# one card, which the provider takes three seconds to answer for (provider.mjs), so that there is
# time to lose a region in between; an account of its own at the provider, whose dashboard it
# shows; and the barcodes and the code its cameras see.
sed -e 's/^\( *\)payments-ui: 1\.0\.0$/\1payments-ui: { artifact: payments-ui@1.0.0, config: { cards: [{ token: tok_slow, label: Visa ending 4242, note: Expires 08\/29 }] } }/' -e 's/\$secret: payments\/provider-key/$secret: hartwell\/provider-key/' ../examples/omnichannel/compositions/retail.yaml > compositions/hartwell.yaml
../framework/cli/appd composition compositions/hartwell.yaml > compositions/hartwell.json
mise exec -- node demos/codes.mjs > /dev/null
# A publish request whose signature is not its key's own, for features/appd/offline/trust.feature:
# the catalog as it is built, with a team's key beside 64 bytes that key never produced.
[ -f ../.appd/artifacts/catalog-1.0.0.wasm ] || (cd .. && framework/cli/appd build examples/omnichannel/components/catalog > /dev/null)
mise exec -- node --input-type=module -e '
  import fs from "node:fs";
  const built = "../.appd/artifacts/catalog-1.0.0", manifest = JSON.parse(fs.readFileSync(`${built}.json`, "utf8")), wasm = fs.readFileSync(`${built}.wasm`).toString("base64");
  const signer = JSON.parse(fs.readFileSync("keys/fashion.json", "utf8")).key;
  fs.writeFileSync("compositions/forged.json", JSON.stringify({ manifest, wasm, signer, signature: Buffer.alloc(64, 7).toString("base64") }));
'
