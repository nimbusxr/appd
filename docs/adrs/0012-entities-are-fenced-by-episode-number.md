# ADR 12: Entities are fenced by episode number

Status: accepted

**In the context of** a stored entity whose owning component is replaced, or split into
variants,
**facing** an older episode writing after a newer one has, and stored data in a schema the new
owner does not know,
**we decided for** fencing by episode number, which only grows, with each variant fenced on its
own, and a declared schema number together with the older ones a component reads
**and neglected** letting an older episode finish its writes, and reading stored data of any
schema as if it were current,
**to achieve** one owner at a time on one database, and an entity that passes between variants
one operation at a time,
**accepting** that a request still running in an older episode is refused once a newer one has
touched the entity, and that an entity in an unread schema is refused until someone migrates it,
**because** data silently reinterpreted is worse than data refused.

## Detail

Episode numbers only grow. Once a newer episode of the owning component has touched an entity,
an older one is refused. Variants of one component are fenced each on its own, so an entity
passes between them, one operation at a time, on one database. A component declares its entity
schema number and which older ones it reads; an entity stored at a schema the new owner does not
read is refused, not silently reinterpreted.
