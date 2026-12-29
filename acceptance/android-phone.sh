#!/bin/sh
# The phone that the scenarios on Android run on: one of this project's own, of an Android that is installed (`sdkmanager`
# installs one). It is made once, and is there from then on.
set -e
android="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
# An emulator runs only what is for the processor it is on.
case "$(uname -m)" in arm64 | aarch64) abi=arm64-v8a ;; *) abi=x86_64 ;; esac
"$android/emulator/emulator" -list-avds | grep -qx appd-phone || echo no | "$android/cmdline-tools/latest/bin/avdmanager" --silent create avd --name appd-phone --device pixel_9 --package "system-images;android-36;google_apis;$abi" > /dev/null
phone="${ANDROID_AVD_HOME:-$HOME/.android/avd}/appd-phone.avd"
# On a Mac it draws with the graphics chip: without, it takes nearly twice as much of the processors. On Linux it draws without, as axx has it
# there. It has a front camera, as its Android says it has: an app that wants a camera looks for that one for six seconds.
# (Said to the emulator as well there, as axx does: what is kept is taken only by one that was told the same.)
[ "$(uname)" = Darwin ] && gpu=host said= || gpu=swiftshader_indirect said="-gpu swiftshader_indirect"
if ! grep -qx "hw.gpu.mode=$gpu" "$phone/config.ini" || ! grep -qx hw.camera.front=emulated "$phone/config.ini"; then
  { grep -vE '^hw\.(gpu\.enabled|gpu\.mode|camera\.front) *=' "$phone/config.ini"; printf 'hw.gpu.enabled=yes\nhw.gpu.mode=%s\nhw.camera.front=emulated\n' "$gpu"; } > "$phone/config.ini.new"
  mv "$phone/config.ini.new" "$phone/config.ini"; rm -rf "$phone/snapshots/default_boot"
fi
# How it is once it was switched on and has calmed down is kept, once, and each phone of a run starts from there: in two
# seconds, where being switched on takes minutes of everything this machine has. (With the camera axx gives
# them: seen with another, it is switched on anew.) It has a lock, as people's phones have, and its PIN is 1234: an app
# that asks for the phone's owner is asked for nothing where there is none. Only what is kept has it: switched on anew,
# the phone would wait for somebody to unlock it.
if ! [ -s "$phone/snapshots/default_boot/ram.bin" ] || ! [ -e "$phone/snapshots/default_boot/lock" ]; then
  phone() { "$android/platform-tools/adb" -s emulator-5590 "$@"; }
  "$android/emulator/emulator" -avd appd-phone -port 5590 -no-snapshot-load -no-snapshot-save -no-window -no-audio -no-boot-anim -camera-back environment $said > /dev/null 2>&1 &
  until [ "$(phone shell getprop sys.boot_completed 2> /dev/null | tr -d '\r')" = 1 ]; do sleep 1; done
  # (Whether it has a lock screen it decides once, some time after it said that it has started. With a PIN by then it would wait for somebody to unlock it.)
  until phone shell logcat -d -s KeyguardTransitionRepository | grep -q 'FINISHED.*to=GONE'; do sleep 1; done
  phone shell locksettings set-pin 1234 > /dev/null
  # (On a machine that is busy, Android may have asked meanwhile whether to close an app that did not answer, or System UI. Kept with that question open, the
  # phone would have it closed by whoever closes all dialogs, as a test's driver does first of all, and without its System UI it locks itself. "Wait" is the answer.)
  hangs() { phone shell dumpsys window windows | grep -m 1 -o 'Application Not Responding: [^ }]*'; }
  waits() {
    phone logcat -d -s ActivityManager:E | grep -E 'ANR in|Reason:' || true
    at=$(phone exec-out uiautomator dump /dev/tty | tr '>' '\n' | sed -n 's/.*id="android:id\/aerr_wait".* bounds="\[\([0-9]*\),\([0-9]*\)\]\[\([0-9]*\),\([0-9]*\)\]".*/\1 \2 \3 \4/p' | awk '{ print int(($1 + $3) / 2), int(($2 + $4) / 2) }')
    [ -z "$at" ] || phone shell input tap $at
  }
  # (Kept in the middle of its start, each phone that wakes from it would go on with that until Android hangs. It is over when it leaves three quarters of
  # its processors alone, for half a minute. Its load average, which is over a minute, would say so two minutes later.)
  calm=0
  until [ $calm = 6 ]; do
    if phone shell 'head -1 /proc/stat; sleep 5; head -1 /proc/stat' | awk '{ sum = 0; for (i = 2; i <= 9; i++) sum += $i; idle = $5 - before; all = sum - then; before = $5; then = sum } END { exit !(NR == 2 && idle > all * 0.75) }'
    then calm=$((calm + 1)); else calm=0; fi
    if hangs; then waits; calm=0; fi
  done
  phone shell dumpsys trust | grep -q deviceLocked=0 || { echo "the Android phone has locked itself: it is not kept" >&2; phone emu kill > /dev/null; exit 1; }
  # (Its log is kept empty. What it said while it was made would be 9 MB, for whoever reads the log as soon as the phone is there, and a phone of this
  # Android gives up its line to adb where it has to send much at once and lacks a piece of memory large enough: "device offline", for a moment.)
  phone logcat -c
  phone emu avd snapshot save default_boot > /dev/null
  touch "$phone/snapshots/default_boot/lock"
  phone shell "locksettings clear --old 1234 && sync" > /dev/null
  phone emu kill > /dev/null
  wait
fi
echo "the Android phone is there: appd-phone"
