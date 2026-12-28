# ADR 62: An outside assistant is let in by the person, with a token for one address that appd signs

Status: accepted; what an assistant has is kept with the person who let it in since ADR 109

**In the context of** assistants that run outside the application (Claude, any MCP client) and
call its tools as a person (ADR 61),
**facing** MCP's rule that its server is an OAuth 2.1 resource server whose tokens are for it
alone, and that the person's own session must never be handed to an assistant,
**we decided for** appd as each application's authorization server: the person, signed in to
the shop in their browser, sees which assistant asks, where it will send them back and which
tools act, and allows it. The assistant gets a code (PKCE S256), then an access token appd
signs (a JWT, HMAC-SHA256, ten minutes, for the one MCP address, with the scopes `read` and
`act`) and a refresh token that changes each time it is used. Assistants are known by a Client
ID Metadata Document,
**and neglected** passing on the person's session, dynamic client registration (deprecated by
MCP), a signature with the host's own key, and tokens kept in a table and looked up on every
call,
**to achieve** that an assistant can do what the person allowed, at that address, for as long
as they let it, and nothing with what it holds anywhere else,
**accepting** a secret every host of a deployment shares (`mcp/token-key`), and that every
call of an assistant asks whether it is still let in,
**because** the issuer is the only one that checks the token, so a shared key costs nothing a
signature would save, and HMAC is not broken by a quantum computer (ADR 57).

## Detail

Rules: `framework/core/src/tools.rs` (tokens, PKCE, the documents). Storage and the endpoints:
`framework/host/src/tools.ts`. MCP authorization, version 2026-07-28.

- `/.well-known/oauth-protected-resource/{app}/{scope}/_mcp/{shell}`: the resource and its
  authorization server. `/.well-known/oauth-authorization-server/{app}`: the server.
- A request to the MCP address without a good token is answered 401 with
  `WWW-Authenticate: Bearer resource_metadata=..., scope=...`; a call to an acting tool with a
  `read` token 403 `insufficient_scope`.
- A client id is an HTTPS address whose document names the client and its `redirect_uris`;
  the redirect must be one of them exactly. Plain HTTP is believed only for `localhost` and
  `*.localhost`, and only on a host started for development (`DEV_CLIENTS`).
- Every authorization response carries `iss`.
- What an assistant asked for is kept nowhere until the person allows it, because anybody can ask. It goes with the
  page, signed, and comes back with the answer, within ten minutes (`waiting`). One question is allowed once.
- A code is good once, for a minute, and a refresh token once, for 30 days. One that comes a second time was
  copied, so the assistant is cut off, with every token it has. After a year it has to ask again. The person sees
  whom they let in and can cut one off (ADR 109, `framework/host/src/assistants.ts`).
- Without `mcp/token-key` set, there is no MCP address.
- A token leads where the scope's tools lead. An address alone does not say whether it is a tool's: what goes
  into "/orders/{id}" is the assistant's to choose, and somebody else may serve "/orders/all". So it is
  decided where the route is found (`strays`): what a tool leaves open, the route it comes to leaves open
  too. That holds as well for a tool the person uses through their own page or app, and for one that a
  component of the application uses for them.
- A device is not told that the person is there when it asks with an assistant's token (`wordOn` in
  `framework/host/src/edge.ts`). It goes by such a word while it has no connection, and does not hold it to the tools.
  Nor does it take the assistant for whoever uses the device.
- An assistant that was let in lets no other in. That takes the person's own session.
