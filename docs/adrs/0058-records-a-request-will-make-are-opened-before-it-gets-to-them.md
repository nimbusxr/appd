# ADR 58: The records a request will make are opened before it gets to them

Status: accepted

**In the context of** a sale that makes three new records, a payment, an order and a receipt,
**facing** that a new record is some process's only once that is written down in the bucket, and
that the sale waited for this three times, one after another,
**we decided for** opening those records as soon as their names are known, beside whatever the
request is doing then: the host remembers, for each route, which of the ids and answers a request
was given became names of records,
**and neglected** letting the followers decide whose a new record is, and telling the bucket later,
**to achieve** that a sale takes about as long as its own steps do, however slow the bucket is,
**accepting** that the first sale of a process teaches it and is as slow as before, and that a
request that is refused half way can leave a record behind that is opened and empty,
**because** who gets a record is then still decided in one place. Followers that decided would first
have to know that the bucket does not have the record, and to ask it takes as long as the wait that
was to be saved.

## Detail

A cash sale of one shirt, in the simulated cloud of ADR 56, median of 20:

| how long S3 takes over a request | before | now |
|---|---|---|
| nothing (floci as it is) | 352 ms | 278 ms |
| 30 ms | 426 ms | 316 ms |
| 100 ms | 670 ms | 400 ms |

`framework/host/src/ahead.ts`. An id follows from what a request was begun with (ADR 46), so a record that is
named after one can be opened as the request begins. A number is handed out before the order is made,
and the payment and the receipt have the order's number in their names. Opening does what comes
before the first operation and nothing else: a process has the record, and the component that
implements its kind owns it. Somebody who asks for a record that does not exist does the same.

What is remembered holds for one generation of the composition and one choice of variants, so a
record is opened by the version that will operate on it. A guess that a request did not need is
dropped when the request ends. All of it is in the process's memory, and losing it costs time only.

No component has anything to do with this, and it works without followers too.
