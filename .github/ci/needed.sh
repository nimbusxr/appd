#!/usr/bin/env bash
# Which jobs of ci.yml a change needs, by the files it changes, one on each line of stdin. It says rust, web, apple and acceptance,
# each true or false, and download: whether release.yml has to build and try what somebody downloads, and the image. What is
# always run is not said here. A file that no line below knows needs them all.
#   git diff --name-only HEAD^1 HEAD | .github/ci/needed.sh
#   .github/ci/needed.sh all | none
set -euo pipefail

rust=false web=false apple=false acceptance=false download=false
every() { rust=true web=true apple=true; }
case "${1:-}" in
  all) every; acceptance=true; download=true ;;
  none) ;;
  *)
    while IFS= read -r file; do
      case "$file" in
        "") ;;
        # What only people read, the website, and what runs against a host that is up (the scenarios).
        *.md | docs/* | LICENSE | NOTICE | acceptance/features/* | acceptance/demos/* | .github/ISSUE_TEMPLATE/* | .github/*.svg | .github/*.jpg) ;;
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
        "" | *.md | docs/* | acceptance/* | examples/* | lefthook.yml) ;;
        sdk/go/* | sdk/kotlin/* | sdk/swift/* | sdk/android/* | sdk/dart/* | sdk/react-native/* | sdk/conformance/* | sdk/publish/*) ;;
        starters/swiftui/* | starters/compose/* | starters/flutter/* | starters/react-native/*) ;;
        # What release-please goes by: release.yml tries that each time.
        .github/release-please/* | release-please-config.json | .release-please-manifest.json) ;;
        .github/workflows/release.yml) download=true ;;
        .github/workflows/* | .github/ISSUE_TEMPLATE/* | .github/*.svg | .github/*.jpg) ;;
        *) download=true ;;
      esac
      case "$file" in
        # What is in none of the scenarios that acceptance.yml runs: the website, the videos, the phones, and what only other workflows go by.
        "" | *.md | docs/* | LICENSE | NOTICE | lefthook.yml | .gitignore) ;;
        sdk/swift/* | sdk/android/* | sdk/dart/* | sdk/react-native/* | sdk/conformance/* | starters/swiftui/* | starters/compose/* | starters/flutter/* | starters/react-native/*) ;;
        acceptance/demos/* | acceptance/test-ios/* | acceptance/test-android/* | acceptance/test-flutter/* | */ios/* | */android/* | */flutter/* | examples/library/react-native/*) ;;
        .github/actions/built/* | .github/actions/docker-hub-mirror/* | .github/workflows/acceptance.yml | .github/workflows/ci.yml) acceptance=true ;;
        .github/* | release-please-config.json | .release-please-manifest.json) ;;
        *) acceptance=true ;;
      esac
    done
    ;;
esac
printf 'rust=%s\nweb=%s\napple=%s\nacceptance=%s\ndownload=%s\n' $rust $web $apple $acceptance $download
