#!/usr/bin/env bash
# Which jobs of ci.yml a change needs, by the files it changes, one on each line of stdin. It says rust, web, apple, acceptance and server
# (the scenarios once more, against an edge server), each true or false, and download: whether release.yml has to build and try what somebody
# downloads, and the image; android: whether the scenarios on Android phones run; and ios: whether the project's Mac tries the apps on iPhones
# (mac-mini.yml). What is always run is not said here. A file that no line below knows needs them all.
#   git diff --name-only HEAD^1 HEAD | .github/ci/needed.sh
#   .github/ci/needed.sh all | none
set -euo pipefail

rust=false web=false apple=false acceptance=false server=false download=false android=false ios=false
every() { rust=true web=true apple=true; }
case "${1:-}" in
  all) every; acceptance=true; server=true; download=true; android=true; ios=true ;;
  none) ;;
  *)
    while IFS= read -r file; do
      case "$file" in
        "") ;;
        # What only people read, the website, and what runs against a host that is up (the scenarios).
        *.md | docs/* | LICENSE | NOTICE | osv-scanner.toml | acceptance/features/* | acceptance/demos/* | .github/ISSUE_TEMPLATE/* | .github/*.svg | .github/*.jpg) ;;
        sdk/swift/*) apple=true ;;
        # The host's types are made from Rust, and Rust's tests read these.
        framework/host/src/*.gen.ts | framework/host/src/edge.ts) rust=true web=true ;;
        # The web job builds what is Rust and runs in a browser.
        *.rs | *.json | Cargo.lock | *Cargo.toml) rust=true web=true ;;
        *.ts | *.tsx | *.mjs | *.js | *.js.txt | *.css | *.html | *.go | *go.mod | *go.sum | *.kt | *.kts) web=true ;;
        *) every ;;
      esac
      case "$file" in
        # The image is started with this page's compose.yaml.
        docs/src/content/docs/guides/servers.md) download=true ;;
        # What is in no download and in no image, and builds none. Here too, what no line knows needs it. (README.md is in each: as a text it breaks nothing.)
        "" | *.md | docs/* | acceptance/* | examples/* | lefthook.yml | osv-scanner.toml) ;;
        sdk/go/* | sdk/kotlin/* | sdk/swift/* | sdk/android/* | sdk/dart/* | sdk/react-native/* | sdk/conformance/* | sdk/publish/*) ;;
        starters/swiftui/* | starters/compose/* | starters/flutter/* | starters/react-native/* | starters/pieces/go/* | starters/pieces/kotlin/*) ;;
        # What release-please goes by: release.yml tries that each time.
        .github/release-please/* | release-please-config.json | .release-please-manifest.json) ;;
        .github/workflows/release.yml) download=true ;;
        .github/workflows/* | .github/actions/android/* | .github/ISSUE_TEMPLATE/* | .github/*.svg | .github/*.jpg) ;;
        *) download=true ;;
      esac
      case "$file" in
        # What is in none of the scenarios that need no phone: the website, the videos, the phones, and what only other workflows go by.
        "" | *.md | docs/* | LICENSE | NOTICE | lefthook.yml | osv-scanner.toml | .gitignore) ;;
        sdk/swift/* | sdk/android/* | sdk/dart/* | sdk/react-native/* | sdk/conformance/* | starters/swiftui/* | starters/compose/* | starters/flutter/* | starters/react-native/*) ;;
        starters/pieces/go/* | starters/pieces/kotlin/*) ;;
        acceptance/demos/* | acceptance/test-ios/* | acceptance/test-android/* | acceptance/test-flutter/* | */ios/* | */android/* | */flutter/* | examples/library/react-native/*) ;;
        acceptance/android-phone.sh | .github/actions/apple-signing/*) ;;
        .github/actions/* | .github/workflows/acceptance.yml | .github/workflows/ci.yml) acceptance=true server=true ;;
        .github/* | release-please-config.json | .release-please-manifest.json) ;;
        *)
          acceptance=true
          case "$file" in
            # What an edge server and those who ask it have nothing to do with: the applications whose scenarios it is not in, what draws screens, the
            # cloud with its followers, and the features that are not run against it (.github/actions/scenarios).
            examples/calculator/* | examples/kafka/* | examples/kubernetes/* | examples/languages/* | examples/library/* | examples/mission/*) ;;
            sdk/web/* | sdk/schemas/* | starters/* | */web/* | *.css | *.jpg | *.png | *.svg) ;;
            framework/relay/* | framework/server/* | acceptance/cloud/* | acceptance/kafka/* | acceptance/test-web/* | acceptance/axx.cloud.yaml | acceptance/axx.github-cloud.yaml) ;;
            acceptance/features/appd/offline/* | acceptance/features/appd/embeds/* | acceptance/features/appd/follows/* | acceptance/features/appd/after/* | acceptance/features/appd/limits/*) server=true ;;
            acceptance/features/examples/omnichannel/offline/* | acceptance/features/examples/distribution/*) server=true ;;
            acceptance/features/*) ;;
            *) server=true ;;
          esac ;;
      esac
      case "$file" in
        # What the apps on iPhones are made of, and their scenarios. (Here a file that no line knows needs nothing: there is one Mac for all of them.)
        *.md | */android/* | */test/* | */Tests/*) ;;
        framework/engine/* | framework/core/* | framework/edge/* | Cargo.lock | Cargo.toml | mise.toml) ios=true ;;
        sdk/swift/* | sdk/react-native/* | sdk/web/src/* | starters/swiftui/* | starters/react-native/*) ios=true ;;
        examples/omnichannel/ios/* | examples/library/react-native/* | acceptance/test-ios/*) ios=true ;;
        acceptance/axx.yaml | acceptance/prepare.sh | acceptance/helper.mjs | acceptance/as-a-node.mjs | .github/workflows/mac-mini.yml) ios=true ;;
        acceptance/features/*) ! grep -qs "@ios" "$file" || ios=true ;;
      esac
      case "$file" in
        # The same for Android, and what makes a phone there. (Nor does a file that no line knows need these: they take longest.)
        *.md | */ios/* | */test/*) ;;
        framework/engine/* | framework/core/* | framework/edge/* | Cargo.lock | Cargo.toml | mise.toml) android=true ;;
        sdk/android/* | sdk/dart/* | sdk/react-native/* | sdk/web/src/* | starters/compose/* | starters/flutter/* | starters/react-native/*) android=true ;;
        examples/omnichannel/android/* | examples/library/react-native/* | acceptance/test-android/* | acceptance/test-flutter/*) android=true ;;
        acceptance/axx.yaml | acceptance/axx.github.yaml | acceptance/prepare.sh | acceptance/helper.mjs | acceptance/as-a-node.mjs | acceptance/android-phone.sh) android=true ;;
        .github/actions/android/* | .github/actions/built/* | .github/actions/rust/* | .github/actions/scenarios/* | .github/workflows/android.yml) android=true ;;
        acceptance/features/*) ! grep -qs "@android" "$file" || android=true ;;
      esac
    done
    ;;
esac
printf 'rust=%s\nweb=%s\napple=%s\nacceptance=%s\nserver=%s\ndownload=%s\nandroid=%s\nios=%s\n' $rust $web $apple $acceptance $server $download $android $ios
