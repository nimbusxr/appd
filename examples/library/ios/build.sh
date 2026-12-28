#!/bin/sh
# Builds the library's app for the iOS simulator: build/Library.app. It needs Xcode and the Rust toolchain mise installs.
# `build.sh device` is the same for a real iPhone, in build/device: whoever has one signs it with an identity of their own.
set -eu
cd "$(dirname "$0")"
case "${1:-simulator}" in
simulator) to=build kind=ios platform=iphonesimulator triple="$(uname -m)-apple-ios17.0-simulator" ;;
device) to=build/device kind=iphone platform=iphoneos triple=arm64-apple-ios17.0 ;;
*) echo "build.sh [simulator | device]" >&2; exit 1 ;;
esac
app="$to/Library.app"
mkdir -p "$to"
# The node that it carries. (It is not one of the package's own files: the app is linked again when it is a newer one.)
sh ../../../framework/edge/phone/build.sh "$kind" "$to/edge"
APPD_EDGE="$PWD/$to/edge" IOS_SDK="$(xcrun --sdk "$platform" --show-sdk-path)"; export APPD_EDGE IOS_SDK
[ "$to/swift/release/Library" -nt "$to/edge/libappd_edge.a" ] || rm -f "$to/swift/release/Library"
xcrun swift build --disable-sandbox -c release --sdk "$IOS_SDK" --triple "$triple" --scratch-path "$to/swift" > "$to/swift.log" 2>&1 || { grep -E "error" "$to/swift.log" || cat "$to/swift.log"; exit 1; }
rm -rf "$app"
mkdir -p "$app"
cp "$to/swift/release/Library" Info.plist "$app/"
if [ "$platform" = iphoneos ]; then
  plutil -replace CFBundleSupportedPlatforms -json '["iPhoneOS"]' "$app/Info.plist"
else
  codesign --force --sign - "$app" 2>/dev/null
fi
echo "built examples/library/ios/$app"
