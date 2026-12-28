#!/bin/sh
# The phone that the scenarios on Android run on: one of this project's own, of an Android that is installed (`sdkmanager`
# installs one). It is made once, and is there from then on.
set -e
android="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
"$android/emulator/emulator" -list-avds | grep -qx appd-phone || echo no | "$android/cmdline-tools/latest/bin/avdmanager" --silent create avd --name appd-phone --device pixel_9 --package "system-images;android-36;google_apis;arm64-v8a" > /dev/null
phone="${ANDROID_AVD_HOME:-$HOME/.android/avd}/appd-phone.avd"
# It draws with this machine's graphics chip: without, it takes nearly twice as much of the processors. It has
# a front camera, as its Android says it has: an app that wants a camera looks for that one for six seconds.
if ! grep -qx hw.gpu.mode=host "$phone/config.ini" || ! grep -qx hw.camera.front=emulated "$phone/config.ini"; then
  { grep -vE '^hw\.(gpu\.enabled|gpu\.mode|camera\.front) *=' "$phone/config.ini"; printf 'hw.gpu.enabled=yes\nhw.gpu.mode=host\nhw.camera.front=emulated\n'; } > "$phone/config.ini.new"
  mv "$phone/config.ini.new" "$phone/config.ini"; rm -rf "$phone/snapshots/default_boot"
fi
# How it is a minute after it was switched on is kept, once, and each phone of a run starts from there: in two
# seconds, where being switched on takes a minute of everything this machine has. (With the camera axx gives
# them: seen with another, it is switched on anew.) It has a lock, as people's phones have, and its PIN is 1234: an app
# that asks for the phone's owner is asked for nothing where there is none. Only what is kept has it: switched on anew,
# the phone would wait for somebody to unlock it.
if ! [ -s "$phone/snapshots/default_boot/ram.bin" ] || ! [ -e "$phone/snapshots/default_boot/lock" ]; then
  phone() { "$android/platform-tools/adb" -s emulator-5590 "$@"; }
  "$android/emulator/emulator" -avd appd-phone -port 5590 -no-snapshot-load -no-snapshot-save -no-window -no-audio -no-boot-anim -camera-back environment > /dev/null 2>&1 &
  until [ "$(phone shell getprop sys.boot_completed 2> /dev/null | tr -d '\r')" = 1 ]; do sleep 1; done
  phone shell locksettings set-pin 1234 > /dev/null
  sleep 60
  phone emu avd snapshot save default_boot > /dev/null
  touch "$phone/snapshots/default_boot/lock"
  phone shell "locksettings clear --old 1234 && sync" > /dev/null
  phone emu kill > /dev/null
  wait
fi
echo "the Android phone is there: appd-phone"
