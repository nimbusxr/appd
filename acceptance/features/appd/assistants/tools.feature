Feature: An assistant uses the shop's tools, as the person who let it in
  Each team's component offers some of its routes to assistants as tools: the catalog finds a
  product, inventory says what a store has, assistance calls someone over. appd offers the shop's
  tools at one MCP address. An assistant comes with a token appd signed when the person let it
  in: here a scenario signs one as appd would. A tool is its route, called as that person, with
  the same checks; the token is good for nothing else.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: An assistant sees the shop's tools, and which of them change something
    Given a PUT request to /_admin/apps/tools-list/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the helper command is run with "let-in tools-list/ecommerce/shop --as key-ada-5d0c81f3 --grant grant-tools-list"
    And the ada token with the following properties:
      | key             | ${sys:mcp.key}                                 |
      | claim.iss       | ${sys:host.url}/tools-list                     |
      | claim.aud       | ${sys:host.url}/tools-list/ecommerce/_mcp/shop |
      | claim.sub       | acct_7f3a9c2e41b8d605                          |
      | claim.scope     | read act                                       |
      | claim.grant     | grant-tools-list                               |
      | claim.client_id | ${sys:assistant.client}                        |
    When the shop mcp server with the following properties:
      | url                  | ${sys:host.url}/tools-list/ecommerce/_mcp/shop |
      | header.Authorization | Bearer ${token:ada}                            |
    Then the shop mcp server has the find_product tool with the following properties:
      | annotations.readOnlyHint | true |
      | inputSchema.required[0]  | q    |
    And the shop mcp server has the store_stock tool with the following properties:
      | annotations.readOnlyHint | true  |
      | inputSchema.required[0]  | store |
      | inputSchema.required[1]  | sku   |
    And the shop mcp server has the call_for_assistance tool with the following properties:
      | annotations.readOnlyHint    | false |
      | annotations.destructiveHint | true  |

  Scenario: An assistant finds a product by what it is
    Given a PUT request to /_admin/apps/tools-find/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the helper command is run with "let-in tools-find/ecommerce/shop --as key-ada-5d0c81f3 --grant grant-tools-find"
    And the ada token with the following properties:
      | key             | ${sys:mcp.key}                                 |
      | claim.iss       | ${sys:host.url}/tools-find                     |
      | claim.aud       | ${sys:host.url}/tools-find/ecommerce/_mcp/shop |
      | claim.sub       | acct_7f3a9c2e41b8d605                          |
      | claim.scope     | read                                           |
      | claim.grant     | grant-tools-find                               |
      | claim.client_id | ${sys:assistant.client}                        |
    And the shop mcp server with the following properties:
      | url                  | ${sys:host.url}/tools-find/ecommerce/_mcp/shop |
      | header.Authorization | Bearer ${token:ada}                            |
    When the find_product tool is called on the shop mcp server with the following arguments:
      | q | walking boots |
    Then the find_product tool's result has the following properties:
      | products[0].sku   | boots              |
      | products[0].name  | Fell Walking Boots |
      | products[0].price | 14900              |
      | products[1]       | undefined          |

  Scenario: An assistant asks what a store has of a product
    Given a PUT request to /_admin/apps/tools-stock/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /tools-stock/store-001/inventory/boots/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 2 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the helper command is run with "let-in tools-stock/ecommerce/shop --as key-ada-5d0c81f3 --grant grant-tools-stock"
    And the ada token with the following properties:
      | key             | ${sys:mcp.key}                                  |
      | claim.iss       | ${sys:host.url}/tools-stock                     |
      | claim.aud       | ${sys:host.url}/tools-stock/ecommerce/_mcp/shop |
      | claim.sub       | acct_7f3a9c2e41b8d605                           |
      | claim.scope     | read                                            |
      | claim.grant     | grant-tools-stock                               |
      | claim.client_id | ${sys:assistant.client}                         |
    And the shop mcp server with the following properties:
      | url                  | ${sys:host.url}/tools-stock/ecommerce/_mcp/shop |
      | header.Authorization | Bearer ${token:ada}                             |
    When the store_stock tool is called on the shop mcp server with the following arguments:
      | store | store-001 |
      | sku   | boots     |
    Then the store_stock tool's result has the following properties:
      | onHand | 2 |

  Scenario: An assistant calls for assistance for the person, and the call is theirs
    Given a PUT request to /_admin/apps/tools-assist/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the helper command is run with "let-in tools-assist/ecommerce/shop --as key-ada-5d0c81f3 --grant grant-tools-assist"
    And the ada token with the following properties:
      | key             | ${sys:mcp.key}                                   |
      | claim.iss       | ${sys:host.url}/tools-assist                     |
      | claim.aud       | ${sys:host.url}/tools-assist/ecommerce/_mcp/shop |
      | claim.sub       | acct_7f3a9c2e41b8d605                            |
      | claim.scope     | read act                                         |
      | claim.grant     | grant-tools-assist                               |
      | claim.client_id | ${sys:assistant.client}                          |
    And the shop mcp server with the following properties:
      | url                  | ${sys:host.url}/tools-assist/ecommerce/_mcp/shop |
      | header.Authorization | Bearer ${token:ada}                              |
    When the call_for_assistance tool is called on the shop mcp server with the following arguments:
      | store     | store-001               |
      | storeName | Hartwell Mission Street |
      | sku       | boots                   |
    Then the call_for_assistance tool's result has the following properties:
      | status           | open                                                      |
      | customer.name    | Ada Lovelace                                              |
      | product.name     | Fell Walking Boots                                        |
      | messages[1].text | We have told the staff. Someone will be with you shortly. |

  Scenario: An assistant let in only to look things up cannot call someone over
    Given a PUT request to /_admin/apps/tools-readonly/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the helper command is run with "let-in tools-readonly/ecommerce/shop --as key-ada-5d0c81f3 --grant grant-tools-readonly"
    And the ada token with the following properties:
      | key             | ${sys:mcp.key}                                     |
      | claim.iss       | ${sys:host.url}/tools-readonly                     |
      | claim.aud       | ${sys:host.url}/tools-readonly/ecommerce/_mcp/shop |
      | claim.sub       | acct_7f3a9c2e41b8d605                              |
      | claim.scope     | read                                               |
      | claim.grant     | grant-tools-readonly                               |
      | claim.client_id | ${sys:assistant.client}                            |
    And a 2nd ordered POST request to /tools-readonly/ecommerce/_mcp/shop
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | jsonrpc                | "2.0"               |
      | id                     | 1                   |
      | method                 | tools/call          |
      | params.name            | call_for_assistance |
      | params.arguments.store | store-001           |
      | params.arguments.sku   | boots               |
    And the request is authorized with the ada token for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 403
    And the response header www-authenticate matches .*error="insufficient_scope".* for 2nd ordered response
    And the response payload property error.message is "call_for_assistance changes something: the person did not let this assistant do that" for 2nd ordered response

  Scenario: An assistant with no token is told where the person can let it in
    Given a PUT request to /_admin/apps/tools-none/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /tools-none/ecommerce/_mcp/shop
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | jsonrpc | "2.0"      |
      | id      | 1          |
      | method  | tools/list |
    And a 3rd ordered GET request to /.well-known/oauth-protected-resource/tools-none/ecommerce/_mcp/shop
    And a 4th ordered GET request to /.well-known/oauth-authorization-server/tools-none
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 2nd ordered response status code is 401
    And the response header www-authenticate is 'Bearer scope="read act", resource_metadata="${sys:host.url}/.well-known/oauth-protected-resource/tools-none/ecommerce/_mcp/shop"' for 2nd ordered response
    And the response payload properties for 3rd ordered response are:
      | resource                 | ${sys:host.url}/tools-none/ecommerce/_mcp/shop |
      | authorization_servers[0] | ${sys:host.url}/tools-none                     |
    And the response payload properties for 4th ordered response are:
      | issuer                                         | ${sys:host.url}/tools-none                  |
      | authorization_endpoint                         | ${sys:host.url}/tools-none/_oauth/authorize |
      | code_challenge_methods_supported[0]            | S256                                        |
      | client_id_metadata_document_supported          | true                                        |
      | authorization_response_iss_parameter_supported | true                                        |

  Scenario: A token for another address is not believed
    Given a PUT request to /_admin/apps/tools-elsewhere/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the ada token with the following properties:
      | key             | ${sys:mcp.key}                                          |
      | claim.iss       | ${sys:host.url}/tools-elsewhere                         |
      | claim.aud       | ${sys:host.url}/tools-elsewhere/store-001/_mcp/handheld |
      | claim.sub       | acct_7f3a9c2e41b8d605                                   |
      | claim.scope     | read act                                                |
      | claim.grant     | grant-tools-elsewhere                                   |
      | claim.client_id | ${sys:assistant.client}                                 |
    And a 2nd ordered POST request to /tools-elsewhere/ecommerce/_mcp/shop
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | jsonrpc | "2.0"      |
      | id      | 1          |
      | method  | tools/list |
    And the request is authorized with the ada token for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 401
    And the response header www-authenticate matches .*error="invalid_token".* for 2nd ordered response
    And the response payload property error.message is "this token is for somewhere else" for 2nd ordered response

  Scenario: A token signed with any other key is not believed
    Given a PUT request to /_admin/apps/tools-forged/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the ada token with the following properties:
      | key             | a-key-that-is-not-the-applications-own-key-7c1e  |
      | claim.iss       | ${sys:host.url}/tools-forged                     |
      | claim.aud       | ${sys:host.url}/tools-forged/ecommerce/_mcp/shop |
      | claim.sub       | acct_7f3a9c2e41b8d605                            |
      | claim.scope     | read act                                         |
      | claim.grant     | grant-tools-forged                               |
      | claim.client_id | ${sys:assistant.client}                          |
    And a 2nd ordered POST request to /tools-forged/ecommerce/_mcp/shop
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | jsonrpc | "2.0"      |
      | id      | 1          |
      | method  | tools/list |
    And the request is authorized with the ada token for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 401
    And the response payload property error.message is "this is not a token of ours" for 2nd ordered response

  Scenario: An assistant's token opens no route that is not a tool
    Given a PUT request to /_admin/apps/tools-route/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the helper command is run with "let-in tools-route/ecommerce/shop --as key-ada-5d0c81f3 --grant grant-tools-route"
    And the ada token with the following properties:
      | key             | ${sys:mcp.key}                                  |
      | claim.iss       | ${sys:host.url}/tools-route                     |
      | claim.aud       | ${sys:host.url}/tools-route/ecommerce/_mcp/shop |
      | claim.sub       | acct_7f3a9c2e41b8d605                           |
      | claim.scope     | read act                                        |
      | claim.grant     | grant-tools-route                               |
      | claim.client_id | ${sys:assistant.client}                         |
    And a 2nd ordered GET request to /tools-route/ecommerce/account
    And the request is authorized with the ada token for 2nd ordered request
    And a 3rd ordered GET request to /tools-route/ecommerce/account
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 401
    And the response payload property error.message is "an assistant's token is good for the scope's tools, and this is none of them" for 2nd ordered response
    And the 3rd ordered response status code is 200

  @asvs:1.1.1
  Scenario: Nor does it by how the address of one is written
    Given a PUT request to /_admin/apps/tools-written/composition
    And a request payload using an application/json robins-desk.json resource
    And the request payload properties are:
      | scopes.main.components.placard.config.tools | [{"name":"placard","does":"What a placard says","path":"/placards/{id}"}] |
    And the request is executed
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the helper command is run with "let-in tools-written/main/desk --as key-robin --grant grant-tools-written"
    And the ada token with the following properties:
      | key             | ${sys:mcp.key}                               |
      | claim.iss       | ${sys:host.url}/tools-written                |
      | claim.aud       | ${sys:host.url}/tools-written/main/_mcp/desk |
      | claim.sub       | acct_robin                                   |
      | claim.scope     | read                                         |
      | claim.grant     | grant-tools-written                          |
      | claim.client_id | ${sys:assistant.client}                      |
    And a 2nd ordered GET request to /tools-written/main/placards/7%2Fnotes
    And the request is authorized with the ada token for 2nd ordered request
    And a 3rd ordered GET request to /tools-written/main/placards/7/notes
    And the request is authorized with the ada token for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | placard | 7/notes   |
      | notes   | undefined |
    And the 3rd ordered response status code is 401

  @asvs:8.2.1
  Scenario: Nor what somebody else serves where a tool could be sent
    Given a PUT request to /_admin/apps/tools-beside/composition
    And a request payload using an application/json robins-desk.json resource
    And the request payload properties are:
      | scopes.main.components.placard.config.tools | [{"name":"placard","does":"What a placard says","path":"/placards/{id}"}] |
    And the request is executed
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the helper command is run with "let-in tools-beside/main/desk --as key-robin --grant grant-tools-beside"
    And the ada token with the following properties:
      | key             | ${sys:mcp.key}                              |
      | claim.iss       | ${sys:host.url}/tools-beside                |
      | claim.aud       | ${sys:host.url}/tools-beside/main/_mcp/desk |
      | claim.sub       | acct_robin                                  |
      | claim.scope     | read                                        |
      | claim.grant     | grant-tools-beside                          |
      | claim.client_id | ${sys:assistant.client}                     |
    And the desk mcp server with the following properties:
      | url                  | ${sys:host.url}/tools-beside/main/_mcp/desk |
      | header.Authorization | Bearer ${token:ada}                         |
    And a 2nd ordered GET request to /tools-beside/main/placards/all
    And the request is authorized with the ada token for 2nd ordered request
    When the 2nd ordered request is executed
    And the placard tool is called on the desk mcp server with the following arguments:
      | id | all |
    Then the 2nd ordered response status code is 403
    And the response payload property placards is undefined for 2nd ordered response
    And the placard tool's result is an error
    And the placard tool's result contains "no tool leads to this"

  @asvs:8.2.1
  Scenario: Nor is an assistant taken for the person by a device that has no connection
    Given the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
    And a PUT request to /_admin/apps/lent-cut/composition
    And a request payload using an application/json robins-desk.json resource
    And the request is executed
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the helper command is run with "let-in lent-cut/main/desk --as key-robin --grant grant-lent-cut"
    And the assistant token with the following properties:
      | key             | ${sys:mcp.key}                          |
      | claim.iss       | ${sys:host.url}/lent-cut                |
      | claim.aud       | ${sys:host.url}/lent-cut/main/_mcp/desk |
      | claim.sub       | acct_robin                              |
      | claim.scope     | read                                    |
      | claim.grant     | grant-lent-cut                          |
      | claim.client_id | ${sys:assistant.client}                 |
    And a PUT request to /_edge/nodes/lent-cut-tablet on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | lent-cut        |
      | scopes | ["main"]        |
    And the request is executed on edge
    And the appd command is run with 'enrol lent-cut lent-cut-tablet --node http://127.0.0.1:8790 --scopes main'
    And a 2nd ordered POST request to /_edge/nodes/lent-cut-tablet/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@lent-cut-tablet/lent-cut/main/steps on edge
    And the request header authorization is "Bearer key-robin" for 3rd ordered request on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/lent-cut-tablet/sync on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered GET request to /@lent-cut-tablet/lent-cut/main/steps on edge
    And the request is authorized with the assistant token for 5th ordered request on edge
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /_edge/nodes/lent-cut-tablet/link on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload properties for 6th ordered request on edge are:
      | up | false |
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /@lent-cut-tablet/lent-cut/main/steps on edge
    And the request header authorization is "Bearer key-robin" for 7th ordered request on edge
    And a request payload using an application/json empty content template for 7th ordered request on edge
    And a 8th ordered POST request to /@lent-cut-tablet/lent-cut/main/steps on edge
    And the request is authorized with the assistant token for 8th ordered request on edge
    And a request payload using an application/json empty content template for 8th ordered request on edge
    When the 7th ordered request is executed on edge
    And the 8th ordered request is executed on edge
    And a 9th ordered POST request to /_edge/nodes/lent-cut-tablet/link on edge
    And a request payload using an application/json empty content template for 9th ordered request on edge
    And the request payload properties for 9th ordered request on edge are:
      | up | true |
    And the 9th ordered request is executed on edge
    And a 10th ordered GET request to /@lent-cut-tablet/lent-cut/main/steps on edge
    And the request is authorized with the assistant token for 10th ordered request on edge
    And the 10th ordered request is executed on edge
    And a 11th ordered POST request to /_edge/nodes/lent-cut-tablet/sync on edge
    And the 11th ordered request is executed on edge
    And a 12th ordered POST request to /_edge/nodes/lent-cut-tablet/link on edge
    And a request payload using an application/json empty content template for 12th ordered request on edge
    And the request payload properties for 12th ordered request on edge are:
      | up | false |
    And the 12th ordered request is executed on edge
    And a 13th ordered POST request to /@lent-cut-tablet/lent-cut/main/steps on edge
    And the request header authorization is "Bearer key-robin" for 13th ordered request on edge
    And a request payload using an application/json empty content template for 13th ordered request on edge
    And the 13th ordered request is executed on edge
    Then the 3rd ordered response status code is 200 on edge
    And the 5th ordered response status code is 200 on edge
    And the 7th ordered response status code is 201 on edge
    And the 8th ordered response status code is 403 on edge
    And the response payload property error.code is "NOT_ALLOWED" for 8th ordered response on edge
    And the 13th ordered response status code is 201 on edge

  @asvs:8.2.1
  Scenario: Nor does an assistant let another in, or itself do more
    Given a PUT request to /_admin/apps/lets-in/composition
    And a request payload using an application/json robins-desk.json resource
    And the request is executed
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the helper command is run with "let-in lets-in/main/desk --as key-robin --grant grant-lets-in"
    And the assistant token with the following properties:
      | key             | ${sys:mcp.key}                         |
      | claim.iss       | ${sys:host.url}/lets-in                |
      | claim.aud       | ${sys:host.url}/lets-in/main/_mcp/desk |
      | claim.sub       | acct_robin                             |
      | claim.scope     | read                                   |
      | claim.grant     | grant-lets-in                          |
      | claim.client_id | ${sys:assistant.client}                |
    And the assistant web app with the following properties:
      | url                                          | ${sys:host.url}/lets-in |
      | local storage.appd:lets-in/main/desk:session | ${token:assistant}      |
    And the "/_oauth/authorize?response_type=code&client_id=http%3A%2F%2Fassistant.localhost%3A8086%2Fassistant%2Fclient.json&redirect_uri=http%3A%2F%2Fassistant.localhost%3A8086%2Fassistant%2Fback&code_challenge=zyVHSrORvoRVP2LnZFvUsjduW_DeWB-SuL7rSiT1Bj4&code_challenge_method=S256&state=lets-in&scope=read%20act&resource=http%3A%2F%2F127.0.0.1%3A8787%2Flets-in%2Fmain%2F_mcp%2Fdesk" page of the assistant web app is opened
    When the "Allow" button is clicked
    Then the page shows "only the person themselves lets an assistant in"
    And the page does not show "Connected to"
