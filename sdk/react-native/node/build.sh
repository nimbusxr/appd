#!/bin/sh
# Builds appd's edge host as the library that this package carries: `build.sh ios`, or `build.sh android` (framework/edge/phone/build.sh).
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
exec sh "$here/../../../framework/edge/phone/build.sh" "${1:-}" "$here/${1:-ios}/native"
