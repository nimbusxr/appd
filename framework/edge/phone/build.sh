#!/bin/sh
# Builds the edge host as the library that an app on a phone carries, and puts it into a folder: `build.sh ios <folder>` for the iPhone simulator of
# this Mac, `build.sh iphone <folder>` for a real one, `build.sh android <folder>` for 64-bit ARM, which is what phones have, and an emulator on a Mac.
# It needs what mise installs, and Xcode or the Android SDK with its NDK.
set -eu
[ $# = 2 ] || { echo "build.sh ios | iphone | android <folder>" >&2; exit 1; }
mkdir -p "$2"
to="$(cd "$2" && pwd)"
cd "$(dirname "$0")/../../.."
put() { mkdir -p "$(dirname "$2")"; cmp -s "$1" "$2" || cp "$1" "$2"; echo "built $2"; }
case "$1" in
ios | iphone)
  case "$1-$(uname -m)" in iphone-*) rust=aarch64-apple-ios ;; ios-arm64) rust=aarch64-apple-ios-sim ;; *) rust=x86_64-apple-ios ;; esac
  IPHONEOS_DEPLOYMENT_TARGET=17.0 mise exec -- cargo build --release --quiet -p appd-edge --lib --target "$rust"
  put "target/$rust/release/libappd_edge.a" "$to/libappd_edge.a" ;;
android)
  clang=aarch64-linux-android30-clang sdk="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
  # The newest NDK that has it: a machine often has several.
  tools="$(dirname "$(ls "$sdk"/ndk/*/toolchains/llvm/prebuilt/*/bin/$clang | sort -V | tail -1)")"
  CC_aarch64_linux_android="$tools/$clang" AR_aarch64_linux_android="$tools/llvm-ar" CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$tools/$clang" \
    mise exec -- cargo rustc --release --quiet -p appd-edge --lib --crate-type cdylib --target aarch64-linux-android
  put target/aarch64-linux-android/release/libappd_edge.so "$to/arm64-v8a/libappd_edge.so" ;;
*) echo "build.sh ios | iphone | android <folder>" >&2; exit 1 ;;
esac
