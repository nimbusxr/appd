Feature: Nodes that can reach each other go on without the origin
  A node is under the origin: that is a tree. A node may also be told of other nodes it can
  reach directly, and then it is part of a mesh as well; an application can have both. While
  a node cannot reach the origin it turns to those nodes, for two things.

  Records a team declared to be settled by merge (the store's stock count is one): machines
  the operator enrolled for the same store exchange their copies, in any order, and arrive at
  the same record, with no authority in between. A merge cannot refuse, so the count can be
  briefly wrong; it cannot disagree with itself for long.

  And carrying: a node hands another the requests it is waiting to send, sealed for the
  origin. Whoever carries them can neither read nor change them, and is trusted with nothing.
  If it can reach the origin it passes them on, and brings back what became of each.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  Scenario: Two machines of one store that cannot reach the origin agree on the count
    Given a PUT request to /_admin/apps/mesh-count/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /mesh-count/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/mesh-count-a on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}                        |
      | app    | mesh-count                             |
      | scopes | ["store-001", "ecommerce"]             |
      | peers  | ["${sys:edge.url}/_mesh/mesh-count-b"] |
    And the request is executed on edge
    And a 2nd ordered PUT request to /_edge/nodes/mesh-count-b on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | origin | ${sys:host.url}                        |
      | app    | mesh-count                             |
      | scopes | ["store-001", "ecommerce"]             |
      | peers  | ["${sys:edge.url}/_mesh/mesh-count-a"] |
    And the 2nd ordered request is executed on edge
    And the appd command is run with 'enrol mesh-count mesh-count-a --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And the appd command is run with 'enrol mesh-count mesh-count-b --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 3rd ordered GET request to /@mesh-count-a/mesh-count/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@mesh-count-a/mesh-count/store-001/registers/pos-a/open on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered GET request to /@mesh-count-a/mesh-count/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request on edge
    And the 5th ordered request is executed on edge
    And a 6th ordered GET request to /@mesh-count-a/mesh-count/store-001/registers/pos-a on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request on edge
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /_edge/nodes/mesh-count-a/sync on edge
    And the 7th ordered request is executed on edge
    And a 8th ordered GET request to /@mesh-count-b/mesh-count/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 8th ordered request on edge
    And the 8th ordered request is executed on edge
    And a 9th ordered GET request to /@mesh-count-b/mesh-count/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 9th ordered request on edge
    And the 9th ordered request is executed on edge
    And a 10th ordered POST request to /_edge/nodes/mesh-count-b/sync on edge
    And the 10th ordered request is executed on edge
    And a 11th ordered POST request to /_edge/nodes/mesh-count-a/link on edge
    And a request payload using an application/json empty content template for 11th ordered request on edge
    And the request payload properties for 11th ordered request on edge are:
      | up | false |
    And the 11th ordered request is executed on edge
    And a 12th ordered POST request to /_edge/nodes/mesh-count-b/link on edge
    And a request payload using an application/json empty content template for 12th ordered request on edge
    And the request payload properties for 12th ordered request on edge are:
      | up | false |
    And the 12th ordered request is executed on edge
    And a 13th ordered POST request to /@mesh-count-a/mesh-count/store-001/registers/pos-a/sales on edge
    And a request payload using an application/json empty content template for 13th ordered request on edge
    And the request payload properties for 13th ordered request on edge are:
      | lines           | [{"sku": "mug", "quantity": 2}] |
      | tender.type     | cash                            |
      | tender.tendered | 5000                            |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 13th ordered request on edge
    And the 13th ordered request is executed on edge
    And a 14th ordered POST request to /@mesh-count-b/mesh-count/store-001/inventory/mug/receive on edge
    And a request payload using an application/json empty content template for 14th ordered request on edge
    And the request payload properties for 14th ordered request on edge are:
      | quantity | 3 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 14th ordered request on edge
    And the 14th ordered request is executed on edge
    And a 15th ordered POST request to /_edge/nodes/mesh-count-a/mesh on edge
    And a 16th ordered GET request to /@mesh-count-a/mesh-count/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 16th ordered request on edge
    And a 17th ordered GET request to /@mesh-count-b/mesh-count/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 17th ordered request on edge
    And a 3rd ordered GET request to /mesh-count/store-001/inventory/mug
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    When the 15th ordered request is executed on edge
    And the 16th ordered request is executed on edge
    And the 17th ordered request is executed on edge
    And the 3rd ordered request is executed
    Then the response payload properties for 15th ordered response on edge are:
      | peers[0].enrolled    | mesh-count-b |
      | peers[0].problem     | undefined    |
      | peers[0].theyRefused | []           |
    And the response payload property onHand is '6' for 16th ordered response on edge
    And the response payload property onHand is '6' for 17th ordered response on edge
    And the response payload property onHand is '5' for 3rd ordered response

  Scenario: A machine that carries a request for another cannot read it
    Given a PUT request to /_admin/apps/mesh-sealed/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /mesh-sealed/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/mesh-sealed-a on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}                         |
      | app    | mesh-sealed                             |
      | scopes | ["store-001", "ecommerce"]              |
      | peers  | ["${sys:edge.url}/_mesh/mesh-sealed-b"] |
    And the request is executed on edge
    And a 2nd ordered PUT request to /_edge/nodes/mesh-sealed-b on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | origin | ${sys:host.url}                         |
      | app    | mesh-sealed                             |
      | scopes | ["store-001", "ecommerce"]              |
      | peers  | ["${sys:edge.url}/_mesh/mesh-sealed-a"] |
    And the 2nd ordered request is executed on edge
    And the appd command is run with 'enrol mesh-sealed mesh-sealed-a --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And the appd command is run with 'enrol mesh-sealed mesh-sealed-b --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 3rd ordered GET request to /@mesh-sealed-a/mesh-sealed/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@mesh-sealed-a/mesh-sealed/store-001/registers/pos-a/open on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered GET request to /@mesh-sealed-a/mesh-sealed/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request on edge
    And the 5th ordered request is executed on edge
    And a 6th ordered GET request to /@mesh-sealed-a/mesh-sealed/store-001/registers/pos-a on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request on edge
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /_edge/nodes/mesh-sealed-a/sync on edge
    And the 7th ordered request is executed on edge
    And a 8th ordered GET request to /@mesh-sealed-b/mesh-sealed/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 8th ordered request on edge
    And the 8th ordered request is executed on edge
    And a 9th ordered GET request to /@mesh-sealed-b/mesh-sealed/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 9th ordered request on edge
    And the 9th ordered request is executed on edge
    And a 10th ordered POST request to /_edge/nodes/mesh-sealed-b/sync on edge
    And the 10th ordered request is executed on edge
    And a 11th ordered POST request to /_edge/nodes/mesh-sealed-a/link on edge
    And a request payload using an application/json empty content template for 11th ordered request on edge
    And the request payload properties for 11th ordered request on edge are:
      | up | false |
    And the 11th ordered request is executed on edge
    And a 12th ordered POST request to /_edge/nodes/mesh-sealed-b/link on edge
    And a request payload using an application/json empty content template for 12th ordered request on edge
    And the request payload properties for 12th ordered request on edge are:
      | up | false |
    And the 12th ordered request is executed on edge
    And a 13th ordered POST request to /@mesh-sealed-a/mesh-sealed/store-001/registers/pos-a/sales on edge
    And a request payload using an application/json empty content template for 13th ordered request on edge
    And the request payload properties for 13th ordered request on edge are:
      | lines           | [{"sku": "mug", "quantity": 2}] |
      | tender.type     | cash                            |
      | tender.tendered | 5000                            |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 13th ordered request on edge
    And the 13th ordered request is executed on edge
    And a 14th ordered POST request to /@mesh-sealed-b/mesh-sealed/store-001/inventory/mug/receive on edge
    And a request payload using an application/json empty content template for 14th ordered request on edge
    And the request payload properties for 14th ordered request on edge are:
      | quantity | 3 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 14th ordered request on edge
    And the 14th ordered request is executed on edge
    And a 15th ordered POST request to /_edge/nodes/mesh-sealed-a/mesh on edge
    And the 15th ordered request is executed on edge
    And a 16th ordered GET request to /_edge/nodes/mesh-sealed-b/carried on edge
    When the 16th ordered request is executed on edge
    Then the response payload properties for 16th ordered response on edge are:
      | requests[0].forwarded | false     |
      | requests[0].body      | undefined |
      | requests[0].path      | undefined |
      | requests[0].headers   | undefined |
      | requests[1]           | undefined |
    And the response payload properties for 16th ordered response on edge match:
      | requests[0].from | ^[A-Za-z0-9+/]{43}=$ |

  Scenario: What one machine carried for another reaches the origin once and is not counted twice
    Given a PUT request to /_admin/apps/mesh-carry/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /mesh-carry/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/mesh-carry-a on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}                        |
      | app    | mesh-carry                             |
      | scopes | ["store-001", "ecommerce"]             |
      | peers  | ["${sys:edge.url}/_mesh/mesh-carry-b"] |
    And the request is executed on edge
    And a 2nd ordered PUT request to /_edge/nodes/mesh-carry-b on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | origin | ${sys:host.url}                        |
      | app    | mesh-carry                             |
      | scopes | ["store-001", "ecommerce"]             |
      | peers  | ["${sys:edge.url}/_mesh/mesh-carry-a"] |
    And the 2nd ordered request is executed on edge
    And the appd command is run with 'enrol mesh-carry mesh-carry-a --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And the appd command is run with 'enrol mesh-carry mesh-carry-b --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 3rd ordered GET request to /@mesh-carry-a/mesh-carry/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@mesh-carry-a/mesh-carry/store-001/registers/pos-a/open on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered GET request to /@mesh-carry-a/mesh-carry/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request on edge
    And the 5th ordered request is executed on edge
    And a 6th ordered GET request to /@mesh-carry-a/mesh-carry/store-001/registers/pos-a on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request on edge
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /_edge/nodes/mesh-carry-a/sync on edge
    And the 7th ordered request is executed on edge
    And a 8th ordered GET request to /@mesh-carry-b/mesh-carry/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 8th ordered request on edge
    And the 8th ordered request is executed on edge
    And a 9th ordered GET request to /@mesh-carry-b/mesh-carry/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 9th ordered request on edge
    And the 9th ordered request is executed on edge
    And a 10th ordered POST request to /_edge/nodes/mesh-carry-b/sync on edge
    And the 10th ordered request is executed on edge
    And a 11th ordered POST request to /_edge/nodes/mesh-carry-a/link on edge
    And a request payload using an application/json empty content template for 11th ordered request on edge
    And the request payload properties for 11th ordered request on edge are:
      | up | false |
    And the 11th ordered request is executed on edge
    And a 12th ordered POST request to /_edge/nodes/mesh-carry-b/link on edge
    And a request payload using an application/json empty content template for 12th ordered request on edge
    And the request payload properties for 12th ordered request on edge are:
      | up | false |
    And the 12th ordered request is executed on edge
    And a 13th ordered POST request to /@mesh-carry-a/mesh-carry/store-001/registers/pos-a/sales on edge
    And a request payload using an application/json empty content template for 13th ordered request on edge
    And the request payload properties for 13th ordered request on edge are:
      | lines           | [{"sku": "mug", "quantity": 2}] |
      | tender.type     | cash                            |
      | tender.tendered | 5000                            |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 13th ordered request on edge
    And the 13th ordered request is executed on edge
    And a 14th ordered POST request to /@mesh-carry-b/mesh-carry/store-001/inventory/mug/receive on edge
    And a request payload using an application/json empty content template for 14th ordered request on edge
    And the request payload properties for 14th ordered request on edge are:
      | quantity | 3 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 14th ordered request on edge
    And the 14th ordered request is executed on edge
    And a 15th ordered POST request to /_edge/nodes/mesh-carry-a/mesh on edge
    And the 15th ordered request is executed on edge
    And a 16th ordered POST request to /_edge/nodes/mesh-carry-b/link on edge
    And a request payload using an application/json empty content template for 16th ordered request on edge
    And the request payload properties for 16th ordered request on edge are:
      | up | true |
    And the 16th ordered request is executed on edge
    And a 17th ordered POST request to /_edge/nodes/mesh-carry-a/mesh on edge
    And a 18th ordered GET request to /_edge/nodes/mesh-carry-a/outbox on edge
    And a 3rd ordered GET request to /mesh-carry/store-001/inventory/mug
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And a 4th ordered GET request to /mesh-carry/store-001/registers/pos-a
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request
    And a 5th ordered GET request to /_admin/apps/mesh-carry/claims
    When the 17th ordered request is executed on edge
    And the 18th ordered request is executed on edge
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the response payload properties for 18th ordered response on edge are:
      | requests[0].path   | /registers/pos-a/sales |
      | requests[0].state  | applied                |
      | requests[0].status | 201                    |
      | requests[1]        | undefined              |
    And the response payload property onHand is '6' for 3rd ordered response
    And the response payload properties for 4th ordered response are:
      | sales   | 1    |
      | takings | 2610 |
    And the response payload property claims[0] is undefined for 5th ordered response

  Scenario: A phone that cannot reach the origin reaches it through a store's machine
    Given a PUT request to /_admin/apps/mesh-phone/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/mesh-phone-box on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}            |
      | app    | mesh-phone                 |
      | scopes | ["store-001", "ecommerce"] |
    And the request is executed on edge
    And the appd command is run with 'enrol mesh-phone mesh-phone-box --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 2nd ordered PUT request to /_edge/nodes/mesh-phone on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | origin | ${sys:host.url}                          |
      | app    | mesh-phone                               |
      | peers  | ["${sys:edge.url}/_mesh/mesh-phone-box"] |
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@mesh-phone/mesh-phone/ecommerce/account on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered GET request to /@mesh-phone/mesh-phone/ecommerce/carts/acct_7f3a9c2e41b8d605 on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/mesh-phone/sync on edge
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /_edge/nodes/mesh-phone/link on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload properties for 6th ordered request on edge are:
      | up | false |
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /@mesh-phone/mesh-phone/ecommerce/carts/acct_7f3a9c2e41b8d605/items on edge
    And a request payload using an application/json empty content template for 7th ordered request on edge
    And the request payload properties for 7th ordered request on edge are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 7th ordered request on edge
    And the 7th ordered request is executed on edge
    And a 8th ordered POST request to /_edge/nodes/mesh-phone/mesh on edge
    And a 9th ordered GET request to /_edge/nodes/mesh-phone/outbox on edge
    And a 10th ordered GET request to /_edge/nodes/mesh-phone-box/carried on edge
    And a 2nd ordered GET request to /mesh-phone/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    When the 8th ordered request is executed on edge
    And the 9th ordered request is executed on edge
    And the 10th ordered request is executed on edge
    And the 2nd ordered request is executed
    Then the response payload properties for 8th ordered response on edge are:
      | peers[0].enrolled | null      |
      | peers[0].problem  | undefined |
    And the response payload properties for 9th ordered response on edge are:
      | requests[0].state  | applied |
      | requests[0].status | 201     |
    And the response payload property requests[0] is undefined for 10th ordered response on edge
    And the response payload properties for 2nd ordered response are:
      | lines[0].sku      | mug       |
      | lines[0].quantity | 1         |
      | lines[1]          | undefined |

  Scenario: A copy of a record from a node the operator did not enrol is not merged
    Given a PUT request to /_admin/apps/mesh-forged/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /mesh-forged/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/mesh-forged-box on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}            |
      | app    | mesh-forged                |
      | scopes | ["store-001", "ecommerce"] |
    And the request is executed on edge
    And the appd command is run with 'enrol mesh-forged mesh-forged-box --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 2nd ordered GET request to /@mesh-forged-box/mesh-forged/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@mesh-forged-box/mesh-forged/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/mesh-forged-box/sync on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/mesh-forged-box/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | false |
    And the 5th ordered request is executed on edge
    And a 6th ordered GET request to /@mesh-forged-box/mesh-forged/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request on edge
    When the helper command is run with 'say http://127.0.0.1:8790/_mesh/mesh-forged-box mesh-forged --key acceptance/keys/stranger.json --docs @acceptance/payloads/forged-stock.json'
    And the 6th ordered request is executed on edge
    Then the helper command's output has the following properties:
      | status          | 200                                           |
      | said.taken      | 0                                             |
      | said.refused[0] | mesh-forged/ecommerce/inventory/store-001/mug |
      | said.docs       | []                                            |
    And the response payload property onHand is '5' for 6th ordered response on edge

  Scenario: A node takes no word that is not signed by the key it names
    Given a PUT request to /_admin/apps/mesh-unsigned/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/mesh-unsigned on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}            |
      | app    | mesh-unsigned              |
      | scopes | ["store-001", "ecommerce"] |
    And the request is executed on edge
    And a 2nd ordered POST request to /_mesh/mesh-unsigned on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | key       | "D+w6PPTgyi4Q+zW11goz5/oNYSk6QEQQaUKPZrY7Gng=" |
      | payload   | "{}"                                           |
      | signature | "AAAA"                                         |
    When the 2nd ordered request is executed on edge
    Then the 2nd ordered response status code is 400 on edge
    And the response payload property error.code is "UNSIGNED" for 2nd ordered response on edge

  Scenario: What was not sealed for the origin is dropped there
    Given a PUT request to /_admin/apps/mesh-garbage/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /mesh-garbage/_edge/relay
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sealed | ["bm90IHNlYWxlZCBmb3IgYW55b25l"] |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload property outcomes[0] is null for 2nd ordered response
    And the response payload property outcomes[1] is undefined for 2nd ordered response

  Scenario: Nor does what is no request keep back the others that were carried with it
    Given a PUT request to /_admin/apps/mesh-carried/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.door.artifact | doorkeeper@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /mesh-carried/main/door
    When the helper command is run with 'carry mesh-carried acceptance/features/appd/offline/carried.json'
    And the 2nd ordered request is executed
    Then the helper command's output has the following properties:
      | status           | 200  |
      | body.outcomes[0] | null |
      | body.outcomes[1] | null |
      | body.outcomes[2] | null |
      | body.outcomes[3] | null |
      | body.outcomes[4] | null |
    And the helper command's output has a line matching '^      "[A-Za-z0-9+/=]{100,}"$'
    And the response payload properties for 2nd ordered response are:
      | on | true |
