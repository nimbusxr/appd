#!/bin/sh
# Builds the app with Flutter: `build.sh android` for a phone or an emulator, `build.sh ios` for the simulator. It needs Flutter, and the Android
# SDK with its NDK or Xcode and CocoaPods. Flutter makes the project for each, once, and `phones/` is what is ours in them.
set -eu
cd "$(dirname "$0")"
command -v flutter > /dev/null || { echo "There is no Flutter here. A run without these scenarios: axx run --tags 'not @flutter'" >&2; exit 1; }
# (What is on this machine is not fetched again, and Flutter stays the version it is.)
f() { flutter --no-version-check --suppress-analytics "$@"; }
at="${1:-}"
case "$at" in
android) made=build/app/outputs/flutter-apk/app-debug.apk ;;
ios) made=build/ios/iphonesimulator/Runner.app ;;
*) echo "build.sh android | ios" >&2; exit 1 ;;
esac
sh ../../sdk/dart/node/build.sh "$at"
# (A project that another Flutter made is made anew: a newer one refuses what an older one wrote for Gradle.)
by="$(f --version | head -1)"
[ "$(cat "$at/made-by" 2>/dev/null)" = "$by" ] || case "$at" in android) rm -rf ./android ;; ios) rm -rf ./ios ;; esac
[ -d "$at" ] || { f create --no-pub --platforms "$at" --org dev.appd.flutter --project-name starter . > /dev/null; echo "$by" > "$at/made-by"; }
cp -R "phones/$at" .
# (The SDK begins at Android 11. All else in that file is Flutter's, and another in each of its versions.)
[ "$at" = ios ] || sed -i.was 's/minSdk = flutter.minSdkVersion/minSdk = 30/' android/app/build.gradle.kts
f pub get --offline > /dev/null 2>&1 || f pub get > /dev/null
case "$at" in
android) f build apk --debug --no-pub --target-platform "$([ "${ANDROID_ABI:-}" = x86_64 ] && echo android-x64 || echo android-arm64)" ;;
ios) f build ios --simulator --debug --no-pub ;;
esac
echo "built acceptance/test-flutter/$made"
