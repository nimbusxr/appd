Feature: The origin takes a node's requests once, and only as the people who made them
  What a node sends after being cut off carries an id the node gave it and the node's
  signature. The origin applies each id once, however often it arrives. Who made a request is
  the origin's to decide, from the session it carries: what the node says about it counts
  only when the person it names is signed in now.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  Scenario: A request a node sends twice is applied once
    Given a PUT request to /_admin/apps/replay-twice/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the helper command is run with 'replay replay-twice ecommerce POST /carts/acct_7f3a9c2e41b8d605/items --key acceptance/keys/stranger.json --id 5b0c7a52-0d4f-4d0a-9a5e-2f6d1c3b7a10 --body sku=lamp --token key-ada-5d0c81f3'
    And a 2nd ordered GET request to /replay-twice/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    When the helper command is run with 'replay replay-twice ecommerce POST /carts/acct_7f3a9c2e41b8d605/items --key acceptance/keys/stranger.json --id 5b0c7a52-0d4f-4d0a-9a5e-2f6d1c3b7a10 --body sku=lamp --token key-ada-5d0c81f3'
    And the 2nd ordered request is executed
    Then the helper command's output has the following properties:
      | status                 | 201     |
      | replay                 | applied |
      | body.lines[0].quantity | 1       |
    And the response payload properties for 2nd ordered response are:
      | lines[0].sku      | lamp      |
      | lines[0].quantity | 1         |
      | lines[1]          | undefined |

  Scenario: A node cannot give a request a name that is the origin's to give
    Given a PUT request to /_admin/apps/replay-named/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered GET request to /replay-named/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    When the helper command is run with 'replay replay-named ecommerce POST /carts/acct_7f3a9c2e41b8d605/items --key acceptance/keys/stranger.json --id 4c8a2f19-7d3e-4b60-8f25-1a9e6c0d7b42~0~9bc4c0829d0817f8.0 --body sku=lamp --token key-ada-5d0c81f3'
    And the 2nd ordered request is executed
    Then the helper command's output has the following properties:
      | status             | 400                                                   |
      | body.error.code    | BAD_REPLAY                                            |
      | body.error.message | a request made at a node has an id as nodes make them |
    And the response payload property lines[0] is undefined for 2nd ordered response

  Scenario: A node's word on who made a request is not enough
    Given a PUT request to /_admin/apps/replay-word/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/replay-word/claims
    And a 3rd ordered GET request to /replay-word/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    When the helper command is run with 'replay replay-word ecommerce POST /carts/acct_7f3a9c2e41b8d605/items --key acceptance/keys/stranger.json --id 9d1f6a07-3c55-4a1e-8a57-6e0c4b2d8f21 --body sku=lamp --as acct_7f3a9c2e41b8d605'
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the helper command's output has the following properties:
      | status | 401  |
      | replay | held |
    And the response payload properties for 2nd ordered response are:
      | claims[0].state   | held                                                                      |
      | claims[0].subject | acct_7f3a9c2e41b8d605                                                     |
      | claims[0].reason  | made as acct_7f3a9c2e41b8d605 (the node's word), who is not signed in now |
    And the response payload property lines[0] is undefined for 3rd ordered response

  Scenario: What a component breaks down over each time is a claim that says so, and what was done after it arrives
    Given the edge service with the following properties:
      | url | ${sys:edge.url} |
    And a PUT request to /_admin/apps/replay-breaks/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /replay-breaks/main/cloakroom/hook/one/hat
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property note is "Maya's" for 2nd ordered request
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/replay-breaks on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | replay-breaks   |
    And the request is executed on edge
    And a 2nd ordered GET request to /@replay-breaks/replay-breaks/main/cloakroom/hook/one on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/replay-breaks/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/replay-breaks/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered PUT request to /@replay-breaks/replay-breaks/main/cloakroom/hook/one/umbrella on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload property note is "Ada's" for 5th ordered request on edge
    And the 5th ordered request is executed on edge
    And the 5th ordered response status code is 201 on edge
    And a 6th ordered PUT request to /@replay-breaks/replay-breaks/main/cloakroom/hook/one/coat on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload property note is "Kim's" for 6th ordered request on edge
    And the 6th ordered request is executed on edge
    # Meanwhile the origin has a version with a fault.
    And a 3rd ordered PUT request to /_admin/apps/replay-breaks/composition
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | scopes.main.components.cloakroom.artifact    | cloakroom@1.0.0 |
      | scopes.main.components.cloakroom.config.over | ["umbrella"]    |
    And the 3rd ordered request is executed
    And a 7th ordered POST request to /_edge/nodes/replay-breaks/link on edge
    And a request payload using an application/json empty content template for 7th ordered request on edge
    And the request payload properties for 7th ordered request on edge are:
      | up | true |
    And a 4th ordered GET request to /_admin/apps/replay-breaks/claims
    And a 8th ordered GET request to /_edge/nodes/replay-breaks on edge
    When the 7th ordered request is executed on edge
    And the helper command is run with "until /replay-breaks/main/cloakroom/hook/one has.coat=Kim's --each ${sys:edge.url}/_edge/nodes/replay-breaks/sync --within 30"
    And the 4th ordered request is executed
    And the 8th ordered request is executed on edge
    Then the helper command's output has the following properties:
      | has.hat      | Maya's    |
      | has.coat     | Kim's     |
      | has.umbrella | undefined |
    And the response payload properties for 4th ordered response are:
      | claims[0].state  | failed                       |
      | claims[0].method | PUT                          |
      | claims[0].path   | /cloakroom/hook/one/umbrella |
      | claims[0].status | 502                          |
      | claims[1]        | undefined                    |
    And the response payload properties for 4th ordered response match:
      | claims[0].reason | cloakroom@1\.0\.0 failed 8 times: component trapped: .+ |
    And the response payload properties for 8th ordered response on edge are:
      | link           | up |
      | outbox.pending | 0  |
      | outbox.refused | 1  |

  Scenario: What waits until its last try is undone keeps back only what touches the same record, and nobody is told it was refused
    Given the edge service with the following properties:
      | url | ${sys:edge.url} |
    And a PUT request to /_admin/apps/replay-undoes/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/replay-undoes on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | replay-undoes   |
    And the request is executed on edge
    And a 2nd ordered GET request to /@replay-undoes/replay-undoes/main/cloakroom/hook/one on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@replay-undoes/replay-undoes/main/cloakroom/hook/two on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/replay-undoes/sync on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/replay-undoes/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | false |
    And the 5th ordered request is executed on edge
    And a 6th ordered PUT request to /@replay-undoes/replay-undoes/main/cloakroom/hook/one/umbrella on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload property note is "Ada's" for 6th ordered request on edge
    And the 6th ordered request is executed on edge
    And a 7th ordered PUT request to /@replay-undoes/replay-undoes/main/cloakroom/hook/two/scarf on edge
    And a request payload using an application/json empty content template for 7th ordered request on edge
    And the request payload property note is "Ada's" for 7th ordered request on edge
    And the 7th ordered request is executed on edge
    And a 8th ordered PUT request to /@replay-undoes/replay-undoes/main/cloakroom/hook/one/coat on edge
    And a request payload using an application/json empty content template for 8th ordered request on edge
    And the request payload property note is "Ada's" for 8th ordered request on edge
    And the 8th ordered request is executed on edge
    # Meanwhile the origin has a version that breaks down once the umbrella hangs there, and cannot take it down again.
    And a 2nd ordered PUT request to /_admin/apps/replay-undoes/composition
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | scopes.main.components.cloakroom.artifact     | cloakroom@1.0.0 |
      | scopes.main.components.cloakroom.config.half  | ["umbrella"]    |
      | scopes.main.components.cloakroom.config.stuck | true            |
    And the 2nd ordered request is executed
    And a 9th ordered POST request to /_edge/nodes/replay-undoes/link on edge
    And a request payload using an application/json empty content template for 9th ordered request on edge
    And the request payload properties for 9th ordered request on edge are:
      | up | true |
    And the 9th ordered request is executed on edge
    And the helper command is run with "until /replay-undoes/main/cloakroom/hook/two has.scarf=Ada's --each ${sys:edge.url}/_edge/nodes/replay-undoes/sync --within 30"
    And a 10th ordered GET request to /_edge/nodes/replay-undoes/outbox on edge
    And the 10th ordered request is executed on edge
    # And then one without the fault.
    And a 3rd ordered PUT request to /_admin/apps/replay-undoes/composition
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the 3rd ordered request is executed
    And a 11th ordered GET request to /_edge/nodes/replay-undoes/outbox on edge
    And a 4th ordered GET request to /_admin/apps/replay-undoes/claims
    When the helper command is run with "until /replay-undoes/main/cloakroom/hook/one has.coat=Ada's --each ${sys:edge.url}/_edge/nodes/replay-undoes/sync --within 60"
    And the 11th ordered request is executed on edge
    And the 4th ordered request is executed
    Then the response payload properties for 10th ordered response on edge are:
      | requests[0].state | pending |
      | requests[1].state | applied |
      | requests[2].state | pending |
    And the helper command's output has the following properties:
      | has.umbrella | Ada's |
      | has.coat     | Ada's |
    And the response payload properties for 11th ordered response on edge are:
      | requests[0].state | applied |
      | requests[1].state | applied |
      | requests[2].state | applied |
    And the response payload property claims[0] is undefined for 4th ordered response

  Scenario: A claim a person has settled is no longer waiting, and stays on record
    Given a PUT request to /_admin/apps/replay-settle/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the helper command is run with 'replay replay-settle ecommerce POST /carts/acct_7f3a9c2e41b8d605/items --key acceptance/keys/stranger.json --id 2a7e9c14-6b3d-4f0a-b1c8-5d9e0f3a7c42 --body sku=lamp --as acct_7f3a9c2e41b8d605'
    And a 2nd ordered POST request to /_admin/apps/replay-settle/claims/2a7e9c14-6b3d-4f0a-b1c8-5d9e0f3a7c42/settle
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property by is "maya" for 2nd ordered request
    And a 3rd ordered GET request to /_admin/apps/replay-settle/claims
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the helper command is run with 'replay replay-settle ecommerce POST /carts/acct_7f3a9c2e41b8d605/items --key acceptance/keys/stranger.json --id 2a7e9c14-6b3d-4f0a-b1c8-5d9e0f3a7c42 --body sku=lamp --as acct_7f3a9c2e41b8d605'
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | id        | 2a7e9c14-6b3d-4f0a-b1c8-5d9e0f3a7c42 |
      | state     | held                                 |
      | settledBy | maya                                 |
    And the response payload property claims[0] is undefined for 3rd ordered response
    And the helper command's output has the following properties:
      | status | 401     |
      | replay | settled |
