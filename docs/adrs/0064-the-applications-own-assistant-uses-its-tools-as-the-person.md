# ADR 64: The application's own assistant is a component that is handed a shell's tools, looks with them as the person, and never presses one

Status: accepted

**In the context of** an assistant inside the application itself (an "Ask Hartwell" box in the
shop, on the web and in the phone app), which some team owns like any other component,
**facing** that no phone's assistant can be counted on to carry the shop's tools, that a model
does what a text it reads tells it to, and that a component has no network and no session of
its own,
**we decided for** an ordinary component, handed a shell's tools by its composition
(`tools: [shop.ui]` in its configuration): the tools other teams registered with that shell
(ADR 61), the same list appd offers an outside assistant over MCP (ADR 62). The core lets it
use one only for someone signed in, as that person, with what it puts in checked against the
tool's schema, and only a tool that looks: a GET route its team did not mark as acting. A tool
that changes something comes back to the person as a button. Pressing it is the person's own
request to the tool's door (`/_tools/{shell}/{tool}?tell=<route>`), done once however often
it is pressed, and appd then tells the named route of the same scope what came of it, as the
person. The model is an outside call (ADRs 22 and 53): the composition says where it is and names the
key, and the key stays in appd's secrets,
**and neglected** an MCP client inside the component (it would need the network and a token
for a server it runs beside), letting the assistant act and asking the model to be careful,
a confirmation that is only a field in what the model sends, and a second list of tools
written for the assistant,
**to achieve** that an assistant can be added to an application by one team, that it finds out
only what the person asking may see, and that nothing a model reads (a product's description,
a message) can make it change anything: there is no way from the component to a tool that acts,
**accepting** that it cannot do several things in one go without the person pressing each;
that an answer waits for the model, within the eight seconds an outside call has; that asking
again with the same key asks the model again, where the first try did not finish, which reads
and then writes only the assistant's own conversation; and that it runs at the origin only,
so there is no assistant on a device that is cut off,
**because** MCP's annotations on a tool are hints a client may ignore, and what must not
happen has to be impossible where it is decided, not unlikely.

## Detail

The rule for a component: `framework/core/src/context.rs` (`tool`). What a pressed tool tells:
`framework/core/src/tools.rs` (`told`), `framework/host/src/tools.ts` (`useTool`). For a component's author:
`appd::tools::{offered, look}` and `ui::offer`. The reference: `examples/omnichannel/components/assistant`
(the AI team's), which keeps each person's last eight questions as a durable object of their own.

The model is asked through Anthropic's Messages API (`/v1/messages`, version 2026-10-21,
`claude-opus-5-5` unless the composition names another). What a tool answered goes to the
model as a tool's result, never as an instruction; a refusal (`stop_reason: "refusal"`) is
said to the person as one. Acceptance and the film ask axx's stand-in for the model
(`acceptance/models`), never a model.

Scenarios: `acceptance/features/examples/omnichannel/assistance/own-assistant.feature`, and in the iOS app
`acceptance/features/examples/omnichannel/shop/native.feature`.
