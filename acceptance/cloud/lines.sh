#!/bin/sh
# How far the places of this cloud are from each other, and what happens when a line is lost. Where a container is, its
# address says: 10.<cloud>.<place>.<what>. What it sends to another place leaves that much later, and what that one answers
# too: there and back takes twice as long. Each is given its distances as soon as it is there.
#
#   lines              does that for as long as the cloud stands
#   down <region>      the region has lost its lines: it runs on, and what is sent out of it goes nowhere
#   up                 and has them again
region() { case $1 in 1?) echo east ;; 2?) echo west ;; 3?) echo hub ;; 4?) echo people ;; esac; }
# Milliseconds one way. Zones of a region are half a millisecond apart, the regions a continent. And each line has a speed:
# what one connection gets at AWS. (On one without, all of 27 MB came at the same instant, over and over, and that slowed
# them down: it took 19 seconds instead of one.)
SPEED=5gbit
away() {
  case "$1 $2" in
    "east east" | "west west") echo 0.5 ;;
    "east west" | "west east") echo 32 ;;
    "east hub" | "hub east") echo 10 ;;
    "west hub" | "hub west") echo 28 ;;
    "east people" | "people east") echo 12 ;;
    "west people" | "people west") echo 30 ;;
    "hub people" | "people hub") echo 6 ;;
  esac
}

# In the network of one container. (1: it has no address yet.) One that has its distances keeps them, unless it is to be given them
# `again`: to begin anew loses what is on its way there. And one looks new whenever somebody else is the first in it.
apart() {
  why=$1
  set -- $(ip -o -4 addr show | awk '$2 != "lo" { print $2, $4; exit }')
  [ $# = 2 ] || return 1
  dev=$1; at=${2%/*}
  case $at in "10.$CLOUD."*) ;; *) return 0 ;; esac
  [ "$why" = again ] || ! tc qdisc show dev "$dev" | grep -q '^qdisc prio 1:' || return 0
  place=${at#"10.$CLOUD."}; place=${place%.*}; here=$(region "$place")
  tc qdisc del dev "$dev" root 2> /dev/null
  tc qdisc add dev "$dev" root handle 1: prio bands 10 priomap 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0
  band=1
  for there in 11 12 13 21 22 23 31 41; do
    far=$(region $there)
    if [ "$(cat /tmp/down 2> /dev/null)" = "$here" ] && [ "$far" != "$here" ]; then how="loss 100%"
    elif [ "$there" = "$place" ]; then continue
    else how="delay $(away "$here" "$far")ms rate $SPEED"; fi
    band=$((band + 1))
    tc qdisc add dev "$dev" parent "1:$band" handle "${band}0:" netem $how limit 100000
    tc filter add dev "$dev" parent 1: protocol ip prio 1 u32 match ip dst "10.$CLOUD.$there.0/24" flowid "1:$band"
  done
  # What is outside of all this, too, is out of reach of a region without lines.
  if [ "$(cat /tmp/down 2> /dev/null)" = "$here" ]; then
    tc qdisc add dev "$dev" parent 1:a handle a0: netem loss 100%
    tc filter add dev "$dev" parent 1: protocol ip prio 2 u32 match ip dst 0.0.0.0/0 flowid 1:a
  fi
}

# Every network somebody on this machine is in, and who was first in it. (`lsns` says the same, and takes ten to thirty times as long:
# every cloud asks twice a second, and a dozen of them kept several processors busy with nothing else.)
networks() {
  stat -L -c '%i %n' /proc/[0-9]*/ns/net 2> /dev/null |
    awk '{ split($2, at, "/"); pid = at[3] + 0; if (!($1 in first) || pid < first[$1]) first[$1] = pid } END { for (ns in first) print ns, first[ns] }'
}

# Each of these that was not seen before, or each there is. (A number is given again once a network is gone, so it is known by who
# was first in it too.)
all() {
  mkdir -p /tmp/seen
  networks | while read -r ns pid; do
    [ "$1" = again ] || [ ! -e "/tmp/seen/$ns-$pid" ] || continue
    { nsenter -t "$pid" -n sh /usr/local/bin/lines apart "$1" && touch "/tmp/seen/$ns-$pid"; } &
  done
  wait
}

case ${0##*/} in
  down) echo "${1:?which region}" > /tmp/down; all again ;;
  up) rm -f /tmp/down; all again ;;
  *) [ "${1:-}" != apart ] || { apart "$2"; exit; }
    while :; do all new; sleep 0.5; done ;;
esac
