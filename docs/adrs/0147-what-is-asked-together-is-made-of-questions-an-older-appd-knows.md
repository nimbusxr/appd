# ADR 147: What is asked together is made of questions an older appd knows

Status: accepted

**In the context of** servers that are given a new version of appd one after the other, while people use what runs there,
**facing** objects that stay in an old process until that makes way, and a new process that asks them something they were never asked,
**we decided for** one question to every version, `several`, which carries any number of questions that the object has always answered, and which is
taken apart again where whoever was asked does not know it,
**and neglected** a new question for each thing that is worth asking at once, a second way to ask beside each of these, a version number
in every question, and having an object leave an old process because a new one wants something of it,
**to achieve** that a new version asks for as much at once as it likes, and that nobody hears of an old one,
**accepting** that a release takes as long as before while both versions are there, and that a question that is new in itself has to wait
until the old process is gone,
**because** almost all that a new version wants to know differently is more of the same in one message.

## Detail

- **What it was like.** With four new questions at the registry, a cloud was updated as the guide on servers says, with 15 seconds between the two processes. The registry
  was in the old one meanwhile, and 8 of 95 releases were answered with 500, `The RPC receiver does not implement the method`. With `several` it was none of 96. People who
  shopped noticed neither.
- **Where it is**: `framework/host/src/several.ts`. An object that is to be asked so has `several`, which is one line. The types say what it can be asked and what comes back.
- **A question that is new in itself** (`unknown` in `framework/host/src/again.ts`) is taken for one that could not be reached: whoever asked is told to ask again, and an app does so by
  itself. For as long as an operator leaves both versions side by side it is not answered. So what people cannot do without is asked for in one release and relied on in the next.
- **A question that was asked in a release stays**, for the other way round is as frequent: an old process asks an object that is in a new one already.
