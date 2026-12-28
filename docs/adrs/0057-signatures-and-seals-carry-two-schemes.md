# ADR 57: What is signed or sealed is signed or sealed twice, the old way and one that a quantum computer does not break

Status: accepted; built for what is sealed (`framework/core/src/seal.rs`) and the artifacts' digests; not yet
for signatures: the keys of devices, teams and operators are Ed25519 alone

**In the context of** devices, teams and operators that are known by their keys, and requests that
are carried sealed by machines that may not read them,
**facing** that a large quantum computer would forge every Ed25519 signature and open everything
that was sealed with X25519, including what somebody recorded years before, and that NIST means to
deprecate both after 2030 and disallow them after 2035,
**we decided for** both at once: a signature is Ed25519 and ML-DSA-65, good only if both are; what is
sealed is sealed with X-Wing (X25519 and ML-KEM-768); each key, signature and seal begins with
the number of its scheme; and an artifact is named by a digest of 256 bits, not 96,
**and neglected** ML-DSA alone, waiting until it is needed, and SLH-DSA for everything,
**to achieve** that whoever breaks one of the two has nothing, and that the next scheme is a new
number and not a new format,
**accepting** 3.3 KB for a signature instead of 64 bytes, 2 KB for a key instead of 32, and the time
below,
**because** what is sealed today can be recorded today, and devices in shops live for ten years.

## Detail

Microseconds, measured on this machine, natively and in WebAssembly:

| | native | wasm |
|---|---|---|
| Ed25519 sign, check | 8, 17 | 18, 37 |
| ML-DSA-65 sign, check | 234, 21 | 673, 70 |
| X-Wing seal, seal and open | 44, 82 | –, 232 |

- *A name is the whole digest.* A machine is known in short by 64 bits of its key's digest, which
  somebody could match with another key. So what is kept of it has all 256 bits, and a signature is
  checked against the key that has them.
- *The library for ML-DSA is young,* and that is one more reason for both.
- *An answer needs no key of the node's.* In what it seals, a node puts a key for the answer, one for
  each request. Nobody has to be told a key of 1.2 KB for each device. What is sealed grows by
  1.1 KB, once for a request, not for its answer.
- *Where keys live in hardware,* it has to know the scheme. The iPhone's Secure Enclave does.
- *First* what is sealed, because it can be recorded now (done); then keys of devices, which are in the
  field for long.
- *When Ed25519 goes:* when NIST disallows it, or ML-DSA has been looked at for as long.
