# ADR 125: The building blocks have one schema, and it is the SDK's

Status: proposed, a trial on a branch

**In the context of** screens that a component answers as building blocks and an app draws without code for that component,
**facing** that the blocks are written in Rust, Go and Kotlin and drawn on the web, on iOS and on Android, and that a name spelled differently in one of the six is found by nobody until something is missing on a screen,
**we decided for** one JSON Schema of the blocks, `sdk/schemas/blocks.schema.json`, which belongs to the SDK, types made from it by quicktype for each language that components are written in, and nothing of it for anybody who writes a component or an app,
**and neglected** schemas for what applications talk about, with types in the app (built and taken out again: an app that knows a bag has to be released when the bag changes), a format or a generator of our own, and the blocks' names typed by hand in each SDK,
**to achieve** that another screen is a release of a component and of nothing else, while a mistyped style is still found by the compiler,
**accepting** what quicktype makes of a schema, and one more tool for whoever works on the SDK (56 npm packages, none of it in what ships),
**because** what is agreed between an app and all components is how to draw, not what is drawn.

## Detail

### Who sees what

Whoever writes a component calls `column([text("Emma").style(style! { font_size: 24 })])` and sees neither the schema nor JSON. Whoever builds an app calls the SDK's screen, and sees them neither. The schema is for whoever adds a
word to the blocks: there it is written once, with what it means, and the three SDKs for components have it with `mise run types`. `mise run types:check`, a part of `mise run test`, fails where one is not what the schema says.

### What is typed, and what is not

What somebody writes down word by word has a type: a style, a press, a condition, a text. A **block** has none. It is the JSON that will be sent, because a component also hands on blocks that another one drew. That one may have been
built with a later SDK, and what a type does not know would be lost in between: the card would arrive without its new part on every screen of a team that did not build since. So `Block::from(card)` keeps all of it.

The other way round, whoever draws passes over what it does not know, block by block. It must not read a whole screen with the generated types: those refuse everything for one new word in a list.

### Another team's blocks

A larger component made of blocks is a component like any other. In `examples/library`, `cards` provides `card.ui`: it is given books and answers with a block for each, for many in one call. `books` and `loans` put them among their own.
A release of `cards` changes all their screens, and neither is built for it. Who asks says what is drawn where no block comes (`drawn_by`), so a release that breaks down leaves plain titles. Who draws answers for each thing by itself (`draw_each`): one book without a title is left out, and the others have their cards. Only a crash ends the whole call.

Measured once, on a laptop that did other work as well: a screen of 200 cards took 42 ms with the cards asked for, 36 ms where the component drew them itself, and 14 ms the second time, since appd says again what it was told (ADR 106).

### With no connection

Nothing here asks for anything while it runs. The components that draw run on a device like all others, and what was released meanwhile is there when it was in reach again.
