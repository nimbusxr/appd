# ADR 47: An entity's operations do not wait for each other's saves

Status: accepted

**In the context of** one record that everybody wants at once, such as the stock of a shirt at six
POS terminals,
**facing** that a save waits for another region, so that one operation after another would sell
some thirty shirts a second at the most, however many processes there are,
**we decided for** handing operations to the component in the order they came and going on with the
next as soon as one is over, while workerd holds back each answer until what it rests on is kept,
**and neglected** answering before it is kept, and splitting such a record into shares,
**to achieve** that operations that came together share one wait,
**accepting** that merging a copy, taking something back and changing the component that implements
the entity each wait until nothing is going on,
**because** the order of what happens to a record is what makes its books right, and the order does
not depend on the disk: only the answers do.

## Detail

`EntityHost` in `framework/host/src/entity.ts`. A new entity is written once by its component, not twice: the
table in which it remembers what it answered is made with its first record.
