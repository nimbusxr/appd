# ADR 131: One that was given another key does not start beside the others

Status: accepted

**In the context of** several instances of appd in one place, which know each other by one secret, `WORKERD_CLUSTER_KEY`,
**facing** that those with different secrets each said at `/ready` that all was well, and refused each other, so that half of what people asked was answered 503,
**we decided for** the keeper comparing a fingerprint of its key with the one in the bucket they share, before it starts workerd, and not starting it beside others that are signed in with another
**and neglected** a `/ready` of our own in front of workerd's, asking the others at each start, and leaving it to the guide,
**to achieve** that such a mistake is seen where it was made, before anybody is sent there,
**accepting** two or three more questions to the bucket at each start, and that a key is changed only by stopping all of them once,
**because** workerd's `/ready` knows nothing of the others, and it has no way to take an old and a new key at a time.

## Detail

- **What the operator sees.** The new instance never says that it is ready, so whatever puts it in place stops there, and those that run go on. Its log says
  `not started: whoever runs at 10.0.0.2:7000 has another WORKERD_CLUSTER_KEY. Give this one the same, or stop all the others first to change it`.
  It looks again every two seconds, and starts by itself once it may.
- **It goes by who is signed in now**, as `appd-relay gone` and `last` do: by the records with a lease that workerd keeps in the bucket. Servers that are gone
  for good keep nobody out for longer than their lease, twenty seconds. What was there before under the same address does not count: it has ended.
- **Where several start at once** nobody is signed in yet. So whoever starts writes down that it does and when, in the same file, `key.json`, and only if nobody
  wrote there meanwhile. For twenty seconds after that nobody with another key starts. One key wins, whichever came first.
- **What is in the bucket** is an HMAC of a fixed sentence with the key, cut to 16 bytes. It says whether two keys are the same and nothing else. A key that can
  be guessed could be tried against it: it is to be 32 random bytes, as `docs/deploying.md` says.
- **Where the bucket does not answer** within three seconds, workerd is started all the same. It needs the bucket itself, and says so.
- **What it does not see:** those of an appd from before this decision write no fingerprint. The first new one beside them starts, whatever key it has.
  The followers' key (`WORKERD_CLUSTER_FOLLOWERS_KEY`) is another one, and is not compared.
- **To change the key** stop all, and start them with the new one. The first may wait up to twenty seconds, if one was started with the old key just before.
- It is `framework/relay/src/key.rs`, asked by `framework/server/keeper.sh`. Should workerd come to say it by itself, or to take two keys at a time, this goes.
