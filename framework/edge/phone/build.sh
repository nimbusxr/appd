#!/bin/sh
# Builds the edge host as the library that an app on a phone carries, and puts it into a folder: `build.sh ios <folder>` for the iPhone simulator of
# this Mac, `build.sh iphone <folder>` for a real one, `build.sh android <folder>` for 64-bit ARM, which is what phones have, and an emulator on a Mac;
# `build.sh xcframework <folder>` for iPhones and for the simulators of a Mac with Apple's processor in one, as others are given it (sdk/publish/).
# It needs what mise installs, and Xcode or the Android SDK with its NDK.
set -eu
[ $# = 2 ] || { echo "build.sh ios | iphone | xcframework | android <folder>" >&2; exit 1; }
mkdir -p "$2"
to="$(cd "$2" && pwd)"
cd "$(dirname "$0")/../../.."
put() { mkdir -p "$(dirname "$2")"; cmp -s "$1" "$2" || cp "$1" "$2"; echo "built $2"; }
case "$1" in
ios | iphone)
  case "$1-$(uname -m)" in iphone-*) rust=aarch64-apple-ios ;; ios-arm64) rust=aarch64-apple-ios-sim ;; *) rust=x86_64-apple-ios ;; esac
  IPHONEOS_DEPLOYMENT_TARGET=17.0 mise exec -- cargo build --release --quiet -p appd-edge --lib --target "$rust"
  put "target/$rust/release/libappd_edge.a" "$to/libappd_edge.a" ;;
xcframework)
  set -- && its="$(mise exec -- rustc --print sysroot)"
  for rust in aarch64-apple-ios aarch64-apple-ios-sim; do
    IPHONEOS_DEPLOYMENT_TARGET=17.0 mise exec -- cargo build --release --quiet -p appd-edge --lib --target $rust
    # (Without what only a debugger or a compiler reads, which is most of it. Rust's own tool does it: after Apple's `strip` no app links, as it breaks
    # what the assembly in there says about its stack.)
    mkdir -p "target/$rust/release/stripped"
    DYLD_FALLBACK_LIBRARY_PATH="$its/lib" "$its/lib/rustlib/$(mise exec -- rustc --print host-tuple)/bin/rust-objcopy" --strip-debug --remove-section=__LLVM,__bitcode \
      --remove-section=__LLVM,__cmdline "target/$rust/release/libappd_edge.a" "target/$rust/release/stripped/libappd_edge.a"
    set -- "$@" -library "target/$rust/release/stripped/libappd_edge.a"
  done
  rm -rf "$to/AppdEdge.xcframework"
  xcrun xcodebuild -create-xcframework "$@" -output "$to/AppdEdge.xcframework" ;;
android)
  clang=aarch64-linux-android30-clang sdk="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
  # The newest NDK that has it: a machine often has several.
  tools="$(dirname "$(ls "$sdk"/ndk/*/toolchains/llvm/prebuilt/*/bin/$clang | sort -V | tail -1)")"
  CC_aarch64_linux_android="$tools/$clang" AR_aarch64_linux_android="$tools/llvm-ar" CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$tools/$clang" \
    mise exec -- cargo rustc --release --quiet -p appd-edge --lib --crate-type cdylib --target aarch64-linux-android
  put target/aarch64-linux-android/release/libappd_edge.so "$to/arm64-v8a/libappd_edge.so" ;;
*) echo "build.sh ios | iphone | xcframework | android <folder>" >&2; exit 1 ;;
esac
