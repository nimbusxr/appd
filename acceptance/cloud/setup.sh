#!/bin/sh
# What an operator does once, when a cloud is new (compose.yaml), and where it is to be at home whenever they say so:
#   setup.sh                 its buckets are made, and who its followers are is written down
#   setup.sh prefers west    from now on it is at home in the west, if it can be
set -eu
[ "${1:-}" != prefers ] || { echo "$2" > /cell/prefers; exit; }
soon() { until curl -fsS -m 2 "$@" 2> /dev/null; do sleep 0.1; done; }
soon -X PUT "http://10.$CLOUD.11.3:4566/appd-east" > /dev/null
soon -X PUT "http://10.$CLOUD.21.3:4566/appd-west" > /dev/null
for follower in 13 23 31; do
  at="http://10.$CLOUD.$follower.20:7100"
  echo "$(soon "$at/v1/status" | sed -E 's/.*"who":"([^"]*)".*/\1/')@$at"
done > /cell/followers
echo east > /cell/prefers
