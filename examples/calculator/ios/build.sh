#!/bin/sh
# Builds the calculator for the iOS simulator: build/Calculator.app. It needs Xcode and the Rust toolchain mise installs. The app
# has no component in it: it fetches it when it is opened for the first time, from the host at APPD_URL (http://127.0.0.1:8787).
# `build.sh device` is the same for a real iPhone, in build/device: whoever has one signs it with an identity of their own. It asks
# a host at an https address only, so APPD_URL has to say one.
# EDGE_PORT=8797, in the simulator, is where a script finds the part of the app that computes, to cut it off and connect it.
set -eu
cd "$(dirname "$0")"
to=build platform=iphonesimulator triple="$(uname -m)-apple-ios17.0-simulator"
case "$(uname -m)" in arm64) rust=aarch64-apple-ios-sim ;; *) rust=x86_64-apple-ios ;; esac
case "${1:-simulator}" in
simulator) ;;
device) to=build/device platform=iphoneos triple=arm64-apple-ios17.0 rust=aarch64-apple-ios ;;
*) echo "build.sh [simulator | device]" >&2; exit 1 ;;
esac
app="$to/Calculator.app" url="${APPD_URL:-http://127.0.0.1:8787}"
case "$platform $url" in iphonesimulator* | *" https:"*) ;; *) echo "build.sh device: APPD_URL has to be an https address, and is $url" >&2; exit 1 ;; esac
mkdir -p "$to"
(cd ../../.. && IPHONEOS_DEPLOYMENT_TARGET=17.0 mise exec -- cargo build --release --quiet -p appd-edge --lib --target "$rust")
IOS_SDK="$(xcrun --sdk "$platform" --show-sdk-path)"; export IOS_SDK
# The library is not one of the package's own files: it is linked again when it is a newer one.
APPD_EDGE="$(cd ../../.. && pwd)/target/$rust/release"; export APPD_EDGE
[ "$to/swift/release/Calculator" -nt "$APPD_EDGE/libappd_edge.a" ] || rm -f "$to/swift/release/Calculator"
xcrun swift build --disable-sandbox -c release --sdk "$IOS_SDK" --triple "$triple" --scratch-path "$to/swift" > "$to/swift.log" 2>&1 || { grep -E "error" "$to/swift.log" || cat "$to/swift.log"; exit 1; }
rm -rf "$app"
mkdir -p "$app"
cp "$to/swift/release/Calculator" Info.plist "$app/"
plutil -replace CalculatorAt -string "$url/calculator/phone/calculator" "$app/Info.plist"
[ -z "${EDGE_PORT:-}" ] || plutil -replace AppdEdgePort -string "$EDGE_PORT" "$app/Info.plist"
if [ "$platform" = iphoneos ]; then
  plutil -replace CFBundleSupportedPlatforms -json '["iPhoneOS"]' "$app/Info.plist"
else
  codesign --force --sign - "$app" 2>/dev/null
fi
echo "built examples/calculator/ios/$app"
