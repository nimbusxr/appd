Feature: Scoped composition
  A scope is a composition of its own. Two stores extend the same template; store-002 runs
  the next version of the point of sale. Each store imports, by name, the capabilities it
  shares with the online channel: the same components and the same authoritative state.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: Two stores run different versions of the point of sale
    Given a PUT request to /_admin/apps/scoped-versions/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/omnichannel.json resource
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/scoped-versions/scopes/store-001/components/pos
    And a 3rd ordered GET request to /_admin/apps/scoped-versions/scopes/store-002/components/pos
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | artifact                     | pos@1.0.0                 |
      | status                       | active                    |
      | capabilities                 | ["store-001/cap:pos"]     |
      | dependsOn.pricing            | ecommerce/pricing         |
      | dependsOn['store.inventory'] | store-001/store-inventory |
    And the response payload properties for 3rd ordered response are:
      | artifact                     | pos@2.0.0                 |
      | status                       | active                    |
      | capabilities                 | ["store-002/cap:pos"]     |
      | dependsOn.pricing            | ecommerce/pricing         |
      | dependsOn['store.inventory'] | store-002/store-inventory |

  Scenario: Rolling one store back leaves the other store untouched
    Given a PUT request to /_admin/apps/scoped-rollback/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/omnichannel.json resource
    And the request is executed
    And a 2nd ordered POST request to /scoped-rollback/store-001/inventory/tee/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /scoped-rollback/store-001/registers/front/open
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /scoped-rollback/store-001/registers/front/sales
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | lines           | [{"sku":"tee","quantity":1}] |
      | tender.type     | cash                         |
      | tender.tendered | 3000                         |
    And the 4th ordered request is executed
    And a 5th ordered PUT request to /_admin/apps/scoped-rollback/scopes/store-002/components/pos
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | artifact | pos@1.0.0 |
    And a 6th ordered POST request to /scoped-rollback/store-001/registers/front/sales
    And a request payload using an application/json empty content template for 6th ordered request
    And the request payload properties for 6th ordered request are:
      | lines           | [{"sku":"tee","quantity":1}] |
      | tender.type     | cash                         |
      | tender.tendered | 2500                         |
    And a 7th ordered GET request to /_admin/apps/scoped-rollback/scopes/store-002/components/pos
    And a 8th ordered GET request to /_admin/apps/scoped-rollback/scopes/store-002/components/cash-payments
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    And the 8th ordered request is executed
    Then the response header x-served-by is 'pos@1.0.0' for 4th ordered response
    And the 5th ordered response status code is 200
    And the 6th ordered response status code is 201
    And the response header x-served-by is 'pos@1.0.0' for 6th ordered response
    And the response payload properties for 6th ordered response are:
      | register.sales   | 2    |
      | register.takings | 5000 |
      | change           | 0    |
    And the response payload properties for 7th ordered response are:
      | artifact | pos@1.0.0 |
      | status   | active    |
    And the response payload properties for 8th ordered response are:
      | status            | active        |
      | dependsOn.pos     | store-002/pos |
      | registrationCount | 1             |

  Scenario: Both stores sell from the shared catalog and write to the shared inventory and orders
    Given a PUT request to /_admin/apps/scoped-shared/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/omnichannel.json resource
    And the request is executed
    And a 2nd ordered POST request to /scoped-shared/store-002/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 4 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /scoped-shared/store-002/registers/pos/open
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /scoped-shared/store-002/registers/pos/sales
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference   | sale-77                      |
      | cashier     | Robin                        |
      | lines       | [{"sku":"mug","quantity":3}] |
      | tender.type | card                         |
    And a 5th ordered GET request to /scoped-shared/ecommerce/orders/sale-77
    And a 6th ordered GET request to /scoped-shared/ecommerce/inventory/store-002/mug
    And a 7th ordered GET request to /scoped-shared/ecommerce/inventory/store-001/mug
    And a 8th ordered GET request to /scoped-shared/store-002/receipts/sale-77
    And a 9th ordered GET request to /scoped-shared/store-001/receipts/sale-77
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    And the 8th ordered request is executed
    And the 9th ordered request is executed
    Then the 4th ordered response status code is 201
    And the response header x-served-by is 'pos@2.0.0' for 4th ordered response
    And the response payload properties for 4th ordered response are:
      | pos                  | 2                   |
      | order.lines[0].name  | Matte Stoneware Mug |
      | order.totals.total   | 3600                |
      | order.payment.method | card                |
      | extras.receipt.path  | /receipts/sale-77   |
    And the response header x-served-by is 'orders@1.0.0' for 5th ordered response
    And the response payload properties for 5th ordered response are:
      | channel  | pos       |
      | location | store-002 |
      | cashier  | Robin     |
      | status   | completed |
    And the response payload property onHand is 1 for 6th ordered response
    And the response payload property onHand is 0 for 7th ordered response
    And the response payload property paidBy is 'card' for 8th ordered response
    And the 9th ordered response status code is 404

  Scenario: A scope that imports one name from two places is refused, and is told which two
    Given a PUT request to /_admin/apps/scoped-twice/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.east.components.board.artifact | noticeboard@1.0.0 |
      | scopes.west.components.board.artifact | noticeboard@1.0.0 |
      | scopes.both.imports.east              | ["board"]         |
      | scopes.both.imports.west              | ["board"]         |
      | scopes.both.components.pins.artifact  | pinner@1.0.0      |
    When the request is executed
    Then the response status code is 400
    And the response payload properties are:
      | error.code    | BAD_IMPORT                                                                                  |
      | error.message | scope "both" imports "board" from "east" and from "west": a name means one thing in a scope |
