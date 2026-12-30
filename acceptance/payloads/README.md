# Payloads

What a scenario hands the `appd` command as a file (`--body @...`, `--inputs @...`, `--docs @...`),
or a request as its body, where it is more than fits on a step's line.

- `short.json`: a register sale of one mug, with less cash than it costs: refused, once the mug has been taken.
- `checkout.json`: an order to be shipped, paid with a card.
- `sold-there.json`: what a store's node says its own count answered when it took the mug.
- `unleased.json`: what a store's node says a request was given where it ran, naming an
  order number (777) the origin never gave any node.
- `forged-stock.json`: a copy of a stock record that says a thousand mugs were received,
  as a node nobody enrolled might offer it.
- `slip.json`, `slip-heard.json`: a slip that somebody wants printed, and what a machine that was not enrolled to ask the
  printer says it was told there.
- `borrower-handed.json`: the test component `borrower`, installed with the shop's tools handed
  to it (`tools: [shop.ui]`), as a request to the management API takes it.
- `deployment.json`, `service.json`: three pods called `hello`, and the address in front of them, as `kubectl apply`
  sends them (`features/examples/kubernetes`).
- `undo.json`: what `kubectl rollout undo` sends to go back to the pods of `deployment.json`.
- `connector.json`: what Kafka Connect is told, to read what happened in an application out of the cloud's bucket (`features/appd/events`).
- `long-answer.json`: an application whose first screen has thirty panels, so that its answer is long enough to be packed (4 kB).
- `long-page.json`: an application whose first screen has thirty panels made of building blocks, which every app draws, and more than a phone shows at once.
- `late-panels.json`: a component with eight panels that stand above all of these, and twelve that stand right above the last of them.
