#!/bin/sh
# Builds Hartwell's app for Android: build/outputs/apk/debug/hartwell-debug.apk. It needs the Android
# SDK with its NDK (ANDROID_HOME, or where Android Studio puts it) and what mise installs.
set -eu
cd "$(dirname "$0")"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
# The node that runs what a composition embeds on a device, as a library the app carries.
sh ../../../framework/edge/phone/build.sh android ../../../sdk/android/build/native
mise exec -- gradle --quiet --console=plain "$@" :assembleDebug
echo "built examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk"
