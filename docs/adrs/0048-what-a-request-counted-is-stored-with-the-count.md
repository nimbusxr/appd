# ADR 48: What a request counted is stored with the count, and a store's count ends the origin's

Status: accepted

**In the context of** a sale that the origin had begun when it was lost, and that the store's own
machine then made itself,
**facing** that the record of who counted what was written after the state it describes, so that a
process which died in between left a shirt sold that nobody could put back; and that the
origin's run of the sale could still be going on when the store's arrived, and count after its
count had been taken back,
**we decided for** storing with each operation, in one transaction with the state, a note of what
it wrote and for which request, from which the host brings the record up to date later; and for
a record that is told a store made a sale remembering that: what still runs of that sale here is
given the store's answer and changes nothing,
**and neglected** writing the record first, comparing shelves at night, and locking a sale while
either of the two makes it,
**to achieve** that a sale is off the shelf once, whichever of the two made it and wherever the
other one stopped,
**accepting** that the component's isolate keeps a record that is the host's, beside a state only the
component writes,
**because** two things that have to agree after any failure have to be one write.

## Detail

Found by trials: a region lost while six POS terminals sold through the store's machine left one to six
shirts too few on a shelf of some two hundred sales, in three of four trials.

`note`, `recorded` and `keep` in `framework/host/src/shim.js.txt`, `record` and `$takeBack` in
`framework/host/src/entity.ts`. One save for an operation on such a record, where there were two.
