#!/bin/sh
# Builds the app for Android: build/outputs/apk/debug/starter-debug.apk. It needs the Android SDK with its NDK (ANDROID_HOME, or where Android
# Studio puts it) and what mise installs.
set -eu
cd "$(dirname "$0")"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
# The node that it carries, for going on with no connection.
sh ../../framework/edge/phone/build.sh android ../../sdk/android/build/native
mise exec -- gradle --quiet --console=plain "$@" :assembleDebug
echo "built acceptance/test-android/build/outputs/apk/debug/starter-debug.apk"
