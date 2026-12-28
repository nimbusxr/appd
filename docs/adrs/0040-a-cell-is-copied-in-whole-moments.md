# ADR 40: A cell is copied to the other region in whole moments

Status: superseded by ADR 43

**In the context of** a cell whose bucket has to be in the other region before its own is lost,
**facing** that a cloud's bucket replication promises neither the order of writes nor a moment
they all belong to, so a copy can hold a customer's list of orders and not the order in it,
**we decided for** a copier of our own: several times a second it takes everything the bucket held
as of one second and had not been sent yet, sends it in one bundle, and the other side unpacks
a bundle only when all of it has arrived,
**and neglected** the cloud's replication, copying object by object, and writing to both regions
before a change is answered,
**to achieve** a copy that is the cell as it was at some moment, so that whatever is found in it
goes together,
**accepting** that a region lost without warning takes the last second or two with it, some of
which somebody had been told was done, and that each new home is unprotected until it has been
copied whole for the first time,
**because** losing the last second of a store is something a person can be told about and put right,
and half of a sale is not.

## Detail

Measured with the stores of the production scenarios trading: the copy is one to two seconds
behind. `heal` says how many writes were never copied; they stay in the bucket they were made in,
which is kept.

The moment can be taken because the bucket keeps versions, which the copier tidies away once they
have been sent. A planned move loses nothing: the processes stop first, the rest is sent, and the
other side begins when it has unpacked all of it.

What was lost was told to somebody, its numbers included. A new home therefore goes on 1,000
numbers further in every sequence, including those the copy has never heard of: a store's first
orders can be among what was lost (found by a trial in which 49 order numbers were given twice).
