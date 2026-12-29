# What was made with appd

Seven applications, and one small component in many languages. They are examples: nothing in `framework/`, `sdk/` or
`starters/` knows them.

| | | Open it |
|---|---|---|
| [`library/`](library/README.md) | A library's books, on screens that the component draws itself, in building blocks. No app has a view for any of it | `appd dev compositions/library.yaml`, in its folder |
| [`omnichannel/`](omnichannel/README.md) | Hartwell, a retailer with a shop online and a store on Mission Street, and buy-online-pick-up-in-store emerging from the two. 41 components, each some team's. `web/`, `ios/` and `android/` are how its screens look | `mise run shop` |
| [`distribution/`](distribution/README.md) | No shop: two distribution centers, where kinds of work are components and handhelds go on with no signal | `mise run distribution` |
| [`mission/`](mission/README.md) | Mission control, which watches the other two: how things go for customers and team members, what the teams are trying, what their services promise, and the buttons for whoever decides | `mise run mission` |
| [`calculator/`](calculator/README.md) | A calculator for the iPhone. It fetches its component when it is opened for the first time, and from then on works with a connection and without. Its team changes its keys while the app is open | `mise run calculator` |
| [`kafka/`](kafka/README.md) | Level, a console for Kafka: clusters, brokers, topics, messages, consumer groups, access rules, schemas and connectors, messages that failed and sending them back, and a line for each change about who made it. Other teams put their own parts on its screens | `appd dev`, see there |
| [`kubernetes/`](kubernetes/README.md) | A small Kubernetes: the ordinary `kubectl` talks to it, and real containers start. It shows that a control plane can be an application on appd | `mise run kubernetes` |
| [`languages/`](languages/README.md) | The same small component in C, C++, Zig, Go, Kotlin, AssemblyScript and Rust | |

Each application is a folder of `components/`, the `compositions/` that make an application of them, and `web/`, how it
looks in a browser (the calculator has `ios/` instead, and the small Kubernetes is looked at with `kubectl`). What they call
`extensions/` is built and installed while the application runs. The shop, the distribution centers, mission control and the
calculator want a host first: `mise run serve`. `host.mjs` is how the scripts of the first three ask it.

What is tested of them is in [`acceptance/features/examples/`](../acceptance/README.md).
