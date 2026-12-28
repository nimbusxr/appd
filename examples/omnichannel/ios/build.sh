#!/bin/sh
# Builds Hartwell's app for the iOS simulator: build/Hartwell.app. It needs Xcode and the Rust
# toolchain mise installs: there is no Xcode project, Package.swift says what it is made of.
# `build.sh device` is the same for a real iPhone, in build/device: whoever has one signs it with an identity of their own.
# With AUTHORITY=<file> the app carries that certificate (PEM), and believes only what this authority signed: for a host with a certificate of its own.
set -eu
cd "$(dirname "$0")"
to=build platform=iphonesimulator triple="$(uname -m)-apple-ios17.0-simulator"
case "$(uname -m)" in arm64) rust=aarch64-apple-ios-sim ;; *) rust=x86_64-apple-ios ;; esac
case "${1:-simulator}" in
simulator) ;;
device) to=build/device platform=iphoneos triple=arm64-apple-ios17.0 rust=aarch64-apple-ios ;;
*) echo "build.sh [simulator | device]" >&2; exit 1 ;;
esac
app="$to/Hartwell.app"
mkdir -p "$to"
# appd's edge host, as a library the app carries: the node that runs what a composition embeds on
# a device (framework/edge/).
(cd ../../.. && IPHONEOS_DEPLOYMENT_TARGET=17.0 mise exec -- cargo build --release --quiet -p appd-edge --lib --target "$rust")
sdk="$(xcrun --sdk "$platform" --show-sdk-path)"
# The library is not one of the package's own files: it is linked again when it is a newer one.
APPD_EDGE="$(cd ../../.. && pwd)/target/$rust/release"; export APPD_EDGE
IOS_SDK="$sdk"; export IOS_SDK
[ "$to/swift/release/Hartwell" -nt "$APPD_EDGE/libappd_edge.a" ] || rm -f "$to/swift/release/Hartwell"
xcrun swift build --disable-sandbox -c release --sdk "$sdk" --triple "$triple" --scratch-path "$to/swift" > "$to/swift.log" 2>&1 || { grep -E "error" "$to/swift.log" || cat "$to/swift.log"; exit 1; }
rm -rf "$app"
mkdir -p "$app"
cp "$to/swift/release/Hartwell" "$app/Hartwell"
cp Info.plist "$app/Info.plist"
if [ -n "${AUTHORITY:-}" ]; then cp "$AUTHORITY" "$app/authority.pem"; chmod 644 "$app/authority.pem"; plutil -insert AppdAuthority -string authority.pem "$app/Info.plist"; fi
# What Siri and Shortcuts read to know the app's two actions (Sources/Intents.swift), made as
# Xcode makes it, from what the compiler wrote down of them.
ls "$PWD"/Sources/*.swift > "$to/sources.txt"
find "$PWD/$to/swift/out/Intermediates.noindex/Hartwell.build" -name '*.swiftconstvalues' > "$to/constvalues.txt"
xcrun appintentsmetadataprocessor --output "$app" --toolchain-dir "$(xcode-select -p)/Toolchains/XcodeDefault.xctoolchain" \
  --module-name Hartwell --sdk-root "$sdk" --xcode-version "$(xcodebuild -version | sed -n 's/^Build version //p')" \
  --platform-family iOS --deployment-target 17.0 --target-triple "$triple" \
  --source-file-list "$to/sources.txt" --swift-const-vals-list "$to/constvalues.txt" --deployment-aware-processing --quiet-warnings
if [ "$platform" = iphoneos ]; then
  plutil -replace CFBundleSupportedPlatforms -json '["iPhoneOS"]' "$app/Info.plist"
else
  codesign --force --sign - "$app" 2>/dev/null
fi
echo "built examples/omnichannel/ios/$app"
