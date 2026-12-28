#!/bin/sh
# The voice-over for a demo video (axx.yaml's packs.demo.soundtrack runs this, in this folder's
# parent, once the picture is made).
#
# Each subtitle is said at its time by the voice service on the LAN, with say.txt for the words
# it would get wrong (version numbers). One change first: a line that ends without a full stop
# or a comma, as a title card's does, is given a full stop. Without one, the voice service runs
# it into the next line's sentence and says that line's first words twice.
#
#   DEMO_VOICE_URL   where that service is: http://<host>:<port>/voice
#   DEMO_VOICE       the voice: marketing (the default here), movie or cowboy
set -eu
srt=$(mktemp -t soundtrack).srt
awk 'BEGIN { RS = ""; ORS = "\n\n" }
     $0 ~ /[A-Za-z0-9]$/ { $0 = $0 "." }
     { print }' "$AXX_DEMO_SUBTITLES" > "$srt"
curl -sS --fail-with-body -F srt=@"$srt" -F say=@say.txt \
  "${DEMO_VOICE_URL:?where the voice service is, http://…/voice}?voice=${DEMO_VOICE:-marketing}&seconds=$AXX_DEMO_SECONDS" -o "$AXX_DEMO_SOUNDTRACK"
rm -f "$srt"
