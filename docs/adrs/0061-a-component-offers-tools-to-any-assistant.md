# ADR 61: A component offers tools to any assistant: a tool is one of its routes, described

Status: accepted

**In the context of** people asking an assistant (Claude, Siri, Gemini, the browser's own) to
do what they would otherwise do on a screen: find a product, ask what a store has, call for
assistance,
**facing** that each assistant reaches an application a different way (MCP, WebMCP in the
browser, App Intents on iOS, AppFunctions on Android), that the native two see only what is
built into the app, and that a tool acts as a person,
**we decided for** tools that components register with a shell, as they register panels: a
name, what it does, its input as a JSON schema, the route of the shell's scope that does it,
and whether it acts or only reads. appd offers the shell's tools over MCP, at
`/{app}/{scope}/_mcp/{shell}`; the page registers them with the browser (WebMCP); and the app
has two actions built in once, list the tools and use a tool, for Siri and Gemini,
**and neglected** a built-in assistant at the centre, a handler per tool, an app release per
tool, and tokens that reach every route,
**to achieve** that a team adds a tool without anyone else shipping anything, and that a tool
can do nothing its route would refuse: it is that route, called as the person, with the same
checks, input and done-once,
**accepting** that Siri and Gemini get one generic action rather than a typed one per tool,
and that an outside assistant has to be let in by the person (ADR 62),
**because** the route is already where a team says who may do what; a second door with its
own rules is a second set of rules to get wrong.

## Detail

Rules: `framework/core/src/tools.rs`. The endpoint: `framework/host/src/tools.ts`. A tool's registration:
`appd::screens::Face::tool`. Scenarios: `acceptance/features/appd/assistants/`.

- *A tool is a route of the shell's scope.* `{name}` in its path is taken from the input, the
  rest of the input is the query of a GET and the body of anything else. What the path leaves
  open, the route leaves open too: `/orders/{id}` is for `/orders/:id`, and what somebody else
  serves at `/orders/all` is not reached by saying "all". The input is checked
  against the schema before anything runs. The schema is a small part of JSON Schema: an
  object of strings, numbers, integers and booleans, with `required`, `enum`, lengths and
  bounds; a tool with anything else is not offered.
- *The shell lists its tools for whoever asks*, as it draws its screens: the shop's are a
  shopper's, the handheld's an associate's.
- *A call is a request through the front door*, with the assistant's token and an
  idempotency key, so it is finished if the host dies under it (ADR 41) and is undone if it
  comes to nothing (ADR 53). The token is let in on a route only where a tool of that scope
  calls it, and on a tool that acts only with the `act` scope. With it, an assistant can do
  no more than through MCP.
- *Inside the person's own page or app it is the person's session.* WebMCP and the two native
  actions are used where the person already is, so they use a tool as the page would press a
  button: `POST /{app}/{scope}/_tools/{shell}/{tool}` with the session, which appd checks
  against the tool's schema and turns into the tool's route, as it does for MCP. The page
  registers the shell's tools with `document.modelContext.registerTool` again when the
  session changes; the app reads them when Siri or Gemini asks (`examples/omnichannel/ios/Sources/Intents.swift`,
  its metadata made by `appintentsmetadataprocessor` in `examples/omnichannel/ios/build.sh`).
- *An acting tool says so*: MCP's `destructiveHint`, WebMCP's `consequentialHint`, App
  Intents' confirmation, so the assistant asks the person first.
