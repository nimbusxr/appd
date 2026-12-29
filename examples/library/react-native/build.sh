#!/bin/sh
# Builds the app with React Native: `build.sh android` for a phone or an emulator, `build.sh ios` for the simulator. It needs what mise installs, and the
# Android SDK with its NDK, or Xcode. React Native 0.89 is built with Java 17, and what it brings along for the iPhone it fetches once.
set -eu
cd "$(dirname "$0")"
at="${1:-}"
case "$at" in
android) made=android/app/build/outputs/apk/debug/app-debug.apk ;;
ios) made=ios/build/app/Build/Products/Release-iphonesimulator/Library.app ;;
*) echo "build.sh android | ios" >&2; exit 1 ;;
esac
# (What is on this machine is not fetched again.)
[ node_modules/.package-lock.json -nt package-lock.json ] || mise exec -- npm ci --offline --no-audit --no-fund > /dev/null 2>&1 || mise exec -- npm ci --no-audit --no-fund
sh ../../../sdk/react-native/node/build.sh "$at"
case "$at" in
android)
  export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
  mise exec java@temurin-17 -- gradle --quiet --console=plain -p android "-PreactNativeArchitectures=${ANDROID_ABI:-arm64-v8a}" :app:assembleDebug ;;
ios)
  NODE_BINARY="$(mise exec -- node -p process.execPath)"; export NODE_BINARY
  # (Which packages the app has, and what the native views in them are told, it is told again when that was changed, or when nobody waited for the end.)
  told=ios/build/told
  if [ ! -e $told ] || [ -n "$(find package-lock.json ../../../sdk/react-native/src/*Native*.ts ../../../sdk/react-native/*/src/*Native*.ts -newer $told)" ]; then
    (cd ios && mise exec -- npx --no-install react-native spm); touch $told
  fi
  mise exec -- xcodebuild -quiet -project ios/Library.xcodeproj -scheme Library -configuration Release -destination 'generic/platform=iOS Simulator' -derivedDataPath ios/build/app ARCHS="$(uname -m)" ONLY_ACTIVE_ARCH=YES COMPILER_INDEX_STORE_ENABLE=NO build ;;
esac
echo "built examples/library/react-native/$made"
