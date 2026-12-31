#!/bin/sh
# Runs one workerd process of a cell where the cell is at home, and keeps one running. In a building
# (APPD_SERVES=edge), one of the edge servers that are one node there, or the only one: they are where
# they are, and have no followers. What is confirmed is in BUCKET, everywhere.
#
#   It has threads    in the cloud one for each processor it may use, as far as there is room in LIMIT_MB
#                     for what each of them loads. APPD_THREADS says otherwise.
#   It has another key  than those that are signed in here: they would refuse each other, and half of what people ask. It is
#                     not started, and says so, until it has theirs or they are gone (framework/relay/src/key.rs, ADR 131).
#   It asks systems outside  by what is said of these in /outside/outside.json. Another file counts while all this runs, once it is on every server here: they are
#                     one node, which is in one of them at a time. Until then, and where it is not in order, they go by the last one that counted
#                     (framework/relay/src/outside.rs, ADR 159). One that is started and has another than the rest is not, and says so.
#   Its login for the bucket  may be in a file, /login/bucket or the one that AWS_CREDENTIALS_FILE names. Another one there counts at once
#                     (framework/relay/src/login.rs).
#   It dies           the cell's other processes are told so, and have its objects a moment later
#                     (framework/relay/src/gone.rs): else they would wait until its lease is over, for all they
#                     know it still runs. Then another is started. The same when all of this was killed at
#                     once and starts again.
#   It leaves         it says it is not ready and goes on for LEAVE_MS, until the load balancers have
#                     heard of it and whoever they sent before is answered. Then it ends at once and is
#                     signed out, as if it had died: its objects are with whoever is asked for them a
#                     moment later. (workerd would hand them over one after another, and people would wait
#                     for seconds: ADR 107.) In a building workerd hands over the node by itself. The only
#                     server there has nobody who could still come to it or has to hear that it leaves: it
#                     ends as soon as it has signed out, and what it had is in the bucket (ADR 111).
#   It grows too big  a workerd process never gives back the memory of components it has loaded
#                     (docs/limitations.md). Past LIMIT_MB it leaves, and an empty one takes its place.
#   The machine is short  where nobody set a limit, several on one machine each have three quarters of it for LIMIT_MB. So one that
#   of memory         has grown leaves before the machine has none left, and only one at a time (framework/relay/src/room.rs).
#   The cell moves    a cell is at home in one of its two regions, which its followers remember
#                     (framework/relay/src/home.rs). Each keeper asks them every second. In the region it is
#                     not in, a keeper waits. When it has moved here, and its bucket here has
#                     everything, one is started; when it has moved away, the one here is killed:
#                     nobody takes down what it writes any more.
#   It is cut off     most followers are out of reach, and the cell may be elsewhere before long:
#                     what is here could only give old answers. It is killed before that.
#   TERM              it leaves as it does when it is too big, and nothing takes its place: how a
#                     cell is scaled down.
# Where the others of its place reach it: the container's address. On machines whose containers cannot reach each
# other it is the machine's, which only an operator can say.
me=${APPD_ADDRESS:-$(hostname -i | cut -d' ' -f1)}
state=/state/run; leaving=; child=; looking=; out=
case ${APPD_SERVES:=cloud} in
  cloud) config="cluster.capnp -d state=$state" ;;
  edge) config="server.capnp -d do-storage=$state -d asks=/dev/shm/appd --cluster-addr 0.0.0.0:7000" ;;
  *) echo "APPD_SERVES is cloud or edge" >&2; exit 2 ;;
esac
: "${BUCKET:?has to be the name of a bucket, for all that is confirmed here}"
# workerd itself is to go on for longer than that: it would begin to hand over.
: "${LEAVE_MS:=3000}"
[ "$APPD_SERVES" = edge ] || export WORKERD_SHUTDOWN_DELAY_MS=$((LEAVE_MS + 60000))
trap 'leaving=1; [ -n "$child" ] && leave "$child"; [ -n "$looking" ] && kill "$looking"' TERM INT
say() { echo "[keeper] $(date -u +%T) ${CELL:+cell $CELL: }$*"; }
nap() { sleep "$1" & wait $!; }
# In a building there is little to hand over, and workerd does it by itself in a tenth of a second. Then it goes on for five seconds.
leave() {
  kill -TERM "$1"
  { if [ "$APPD_SERVES" = edge ]; then last; else sleep "$((LEAVE_MS / 1000)).$(printf %03d $((LEAVE_MS % 1000)))"; fi && kill -KILL "$1"; } 2>/dev/null &
}

# What it may use: the machine's, or what the container is held to.
read -r quota period 2>/dev/null < /sys/fs/cgroup/cpu.max || quota=max
cores=$(nproc)
[ "$quota" = max ] || [ $((quota / period)) -ge "$cores" ] || cores=$((quota / period))
memory=$(awk '/^MemTotal/ { print int($2 / 1024) }' /proc/meminfo); held=$(cat /sys/fs/cgroup/memory.max 2>/dev/null || echo max)
# Its limit is a guess where nobody set one: whatever else runs on the machine is not in it.
guessed=; [ -n "$LIMIT_MB" ] || guessed=1
[ "$held" = max ] || [ $((held / 1048576)) -ge "$memory" ] || { memory=$((held / 1048576)); guessed=; }
: "${LIMIT_MB:=$((memory * 3 / 4))}"
# Each thread loads the host and the components it runs for itself: 400 MB with those of a large application, and some room for what goes on in it.
threads=$(((LIMIT_MB - 500) / 500))
[ "$threads" -le "$cores" ] || threads=$cores
# (An edge server is one node, and one thread has that.)
[ "$APPD_SERVES" = cloud ] || threads=1
threads=${APPD_THREADS:-$threads}
[ "$threads" -gt 1 ] && threaded="--multithreaded --loops $threads" || threaded=

# Where the cell is at home: "here <term> ready", "here <term> settling", "there <region>" or "unknown".
# One without followers is where its processes are.
home() {
  [ -n "$WORKERD_CLUSTER_FOLLOWERS" ] || { echo "here 0 ready"; return; }
  RELAY_FOLLOWERS=$WORKERD_CLUSTER_FOLLOWERS RELAY_KEY=$WORKERD_CLUSTER_FOLLOWERS_KEY RELAY_REGION=$REGION RELAY_PREFERS=$(cat /cell/prefers) appd-relay home 2>/dev/null || echo unknown
}

# The helper beside workerd, which makes the encrypted connections that take a certificate, or an authority of the operator's own (framework/tls, ADR 161): those
# in /authorities, as they are now, and those that somebody added. Only this user can open its socket. It outlives a workerd process, and another starts if it ends.
tls=/dev/shm/appd-tls own=/dev/shm/authorities
helps() {
  while rm -rf $tls; mkdir -m 700 $tls; do
    appd-confined --read /etc/ssl --read /etc/resolv.conf --read /etc/hosts --read /etc/nsswitch.conf --read /etc/gai.conf --read /etc/ld.so.cache --read /usr/lib --read /proc --read /sys/fs/cgroup --read /dev/urandom --read $own --write /dev/null --write $tls -- /usr/local/bin/appd-tls $tls/socket $own/all.pem /authorities
    say "the helper for encrypted connections ended ($?): another starts"; sleep 1
  done
}
# It reads a copy of them, all in one file, which this makes anew when one of them changed. (A folder of a Mac that Docker Desktop hands to a container it could
# not read: Landlock allows nothing there, whatever it is told.)
copies() {
  rm -f $own/new
  for one in /authorities/*; do [ ! -f "$one" ] || { cat "$one" && echo; } >> $own/new || return; done 2>/dev/null
  if [ ! -e $own/new ]; then rm -f $own/all.pem; elif ! cmp -s $own/new $own/all.pem; then mv $own/new $own/all.pem; fi
}
mkdir -p $own; copies
while sleep 2; do if copies; then told=; elif [ -z "$told" ]; then told=1; say "one of the files in /authorities cannot be read: those that were there before count"; fi; done &
helps &

# What an operator may change while this runs is in files: the systems outside that an edge server asks by itself, with their addresses and keys, and the login
# for the bucket. workerd is handed copies in memory, which are in nobody's environment and on no other disk, and reads them again by itself. (It could not
# read a folder of a Mac that Docker Desktop hands to a container: Landlock allows nothing there, whatever it is told.)
asks=; [ "$APPD_SERVES" != edge ] || asks=/dev/shm/appd
login=$AWS_CREDENTIALS_FILE; [ -n "$login" ] || [ ! -d /login ] || login=/login/bucket
[ -z "$login" ] || export AWS_CREDENTIALS_FILE=/dev/shm/login/bucket
for one in $asks ${login:+/dev/shm/login}; do mkdir -p -m 700 "$one" || exit; done

# workerd, with only what it needs (framework/server/confined, ADR 90): it reads the host and what a name lookup and
# TLS need, writes to its own state, starts no other program, and has no system call it does not make.
workerd="appd-confined --read /app ${asks:+--read $asks }${login:+--read /dev/shm/login }--read /etc/ssl --read /etc/resolv.conf --read /etc/hosts --read /etc/nsswitch.conf --read /etc/gai.conf --read /etc/ld.so.cache --read /usr/lib --read /proc --read /sys/fs/cgroup --read /dev/urandom --write /dev/null --write $state -- /usr/local/bin/workerd serve --verbose --experimental $threaded"

# Nobody runs here any more: whoever did is signed out. Before another starts, which would be at the same address.
over() { appd-relay gone "$me:7000" "s3://$BUCKET/appd"; }
# Whether the one that leaves here was the only one, as soon as it has signed out. (Not, if others are signed in, or nobody can say.)
last() { appd-relay last "$me:7000" "s3://$BUCKET/appd" 2>/dev/null; }
# Whether those that are signed in have the same key, and ask the same systems outside. Where that is not known, workerd starts all the same.
same_key() { why=$(appd-relay key "$me:7000" "s3://$BUCKET/appd" ${asks:+/outside/outside.json $asks}); [ $? != 3 ]; }
# The two copies, as the files are now, and what is new or wrong there.
logs_in() { [ -z "$login" ] || appd-relay login "$login" "$AWS_CREDENTIALS_FILE" 2>&1; }
hears() { [ -z "$asks" ] || appd-relay outside "$me:7000" "s3://$BUCKET/appd" /outside/outside.json $asks 2>&1; }
# Whether this one is to leave because the machine is short of memory: what it holds, what it held at first, and for how long it has run.
room() { appd-relay room "$me:7000" "s3://$BUCKET/appd" "$1" "$2" "$3" 2>/dev/null; }

# Whether it may stay, every second, until it may not.
look() {
  lost=0 first=0 asked=0 said=
  while sleep 1; do
    now=$(logs_in; hears); [ -z "$now" ] || [ "$now" = "$said" ] || say "$now"; said=$now
    at=$(home)
    case $at in "here $term "*) lost=0 ;; unknown) lost=$((lost + 1)) ;; *) lost=99 ;; esac
    # Three times take six seconds at most; the other region waits for eight (home.rs).
    if [ "$lost" -ge 3 ]; then say "$at. $child is killed"; kill -KILL "$child"; return; fi
    mb=$(awk '/^VmRSS/ { print int($2 / 1024) }' "/proc/$child/status" 2>/dev/null)
    if [ "${mb:-0}" -gt "$LIMIT_MB" ]; then say "$child holds $mb MB, more than $LIMIT_MB: it leaves, and another starts"; leave "$child"; return; fi
    # What it has a minute after its start is what the applications here take. From then on it is asked about every ten seconds.
    ran=$(($(date +%s) - began))
    [ "$first" -gt 0 ] || [ "$ran" -lt 60 ] || first=${mb:-0}
    if [ -n "$guessed" ] && [ "$first" -gt 0 ] && [ $((ran - asked)) -ge 10 ]; then
      asked=$ran
      if room "$mb" "$first" "$ran"; then say "the machine is short of memory, and $child holds $mb MB, $first at first: it leaves, and another starts"; leave "$child"; return; fi
    fi
  done
}

# On this disk stands where the last one ran. If that was here, it ended with whoever watched it.
logs_in > /dev/null
[ "$(cat /state/at 2>/dev/null)" != "$me" ] || over
was= no=
while [ -z "$leaving" ]; do
  at=$(home)
  [ "$at" = "$was" ] || say "$at"
  was=$at
  case $at in "here "*" ready") term=${at#here }; term=${term% ready} ;; *) nap 0.5; continue ;; esac
  if ! why=$(logs_in) || ! same_key; then [ "$why" = "$no" ] || say "$why"; no=$why; nap 2; continue; fi
  # What a process had on its own disk is a copy: the bucket has it all.
  rm -rf "$state"; mkdir -p "$state"; echo "$me" > /state/at
  if [ "$term" != 0 ]; then export WORKERD_CLUSTER_HOME="$REGION" WORKERD_CLUSTER_TERM="$term"; fi
  APPD_READY=http://127.0.0.1:7000/ready WORKERD_CLUSTER_BUCKET="s3://$BUCKET/appd" \
    $workerd /app/framework/host/$config --cluster-advertise "$me:7000" &
  child=$! began=$(date +%s); say "started $child at $me${threaded:+ with $threads threads}"
  [ -z "$leaving" ] || leave "$child" # it was told so while this one was being started
  # Each of its threads loads what the applications here run now, and not once somebody waits for it (`ready` in framework/host/src/runtime.ts):
  # so many connections at once go to as many threads.
  [ "$APPD_SERVES" = edge ] || { while kill -0 "$child" 2>/dev/null && ! curl -s -m 30 -o /dev/null --parallel --parallel-immediate "http://127.0.0.1:8787/_ready?[1-$threads]"; do sleep 0.1; done; } &
  look & looking=$!
  wait "$child"; code=$?
  # A wait that a signal ended says nothing about the child: wait for the child itself.
  while kill -0 "$child" 2>/dev/null; do wait "$child"; code=$?; done
  kill "$looking" 2>/dev/null; looking=
  say "$child ended ($code)"; child=
  over; out=$?
  # The next one starts at once, for people wait. Only one that ends as soon as it has begun is given a rest first.
  [ -n "$leaving" ] || [ "$code" -eq 0 ] || [ $(($(date +%s) - began)) -ge 10 ] || nap 1
done
# Whoever still asks at this address hears that nobody is here. Once the address is gone too they would hear nothing, and
# wait five seconds for it. The others read every three who is left. Where nobody else is signed in, whoever comes next need not wait.
[ "$out" = 0 ] && last || sleep 4
