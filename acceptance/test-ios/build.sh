#!/bin/sh
# Builds the two apps for the iOS simulator: build/Starter.app, which goes on with no connection, and build/Plain.app. It needs Xcode, and what
# mise installs.
set -eu
cd "$(dirname "$0")"
mkdir -p build
# The node that Starter carries. (It is not one of the package's own files: the app is linked again when it is a newer one.)
sh ../../framework/edge/phone/build.sh ios build/edge
APPD_EDGE="$PWD/build/edge"; export APPD_EDGE
[ build/swift/release/Starter -nt build/edge/libappd_edge.a ] || rm -f build/swift/release/Starter
IOS_SDK="$(xcrun --sdk iphonesimulator --show-sdk-path)"; export IOS_SDK
xcrun swift build --disable-sandbox -c release --sdk "$IOS_SDK" --triple "$(uname -m)-apple-ios17.0-simulator" --scratch-path build/swift > build/swift.log 2>&1 || { grep -E "error" build/swift.log || cat build/swift.log; exit 1; }
for name in Starter Plain; do
  app=build/$name.app
  rm -rf "$app"
  mkdir -p "$app"
  cp "build/swift/release/$name" "$app/"
  sed "s/Plain/$name/g; s/appd-plain/appd-$(echo $name | tr A-Z a-z)/; s/\.plain</.$(echo $name | tr A-Z a-z)</" Info.plist > "$app/Info.plist"
  codesign --force --sign - "$app" 2>/dev/null
  echo "built acceptance/test-ios/$app"
done
