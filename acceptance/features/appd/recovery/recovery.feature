Feature: Recovery
  The composition runtime persists every step before taking the next. If it stops in the
  middle of a structural change, it resumes from what it wrote: the activation that was in
  flight is withdrawn completely and run again, and nothing is registered twice.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the outage command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |

  Scenario: The supervisor crashes after a component's first registration and reconciles on its return
    Given a PUT request to /_admin/apps/recovery-fault/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /recovery-fault/ecommerce/carts/basket/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku      | tee |
      | quantity | 2   |
    And the 2nd ordered request is executed
    And a 3rd ordered DELETE request to /_admin/apps/recovery-fault/scopes/ecommerce/components/shipping
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /_admin/apps/recovery-fault/faults
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | on    | register           |
      | entry | ecommerce/shipping |
    And the 4th ordered request is executed
    And a 5th ordered POST request to /_admin/apps/recovery-fault/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | artifact | shipping@1.0.0 |
    And a 6th ordered GET request to /_admin/apps/recovery-fault
    And a 7th ordered GET request to /_admin/apps/recovery-fault/scopes/ecommerce/components/shipping
    And a 8th ordered GET request to /_admin/apps/recovery-fault/structure
    And a 9th ordered GET request to /recovery-fault/ecommerce/checkout/basket/options
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    And the 8th ordered request is executed
    And the 9th ordered request is executed
    Then the 5th ordered response status code is 500
    And the response body contains 'injected fault: supervisor crashed after register' for 5th ordered response
    And the response payload properties for 6th ordered response are:
      | settled    | true |
      | quiet      | true |
      | violations | []   |
    And the response payload properties for 7th ordered response are:
      | status            | active |
      | registrationCount | 2      |
    And the response payload properties for 8th ordered response are:
      | summary.active        | 9  |
      | summary.routes        | 22 |
      | summary.registrations | 2  |
    And the response payload properties for 9th ordered response are:
      | cart.lines[0].quantity | 2         |
      | fulfillment[0].method  | shipping  |
      | fulfillment[1]         | undefined |

  @isolated
  Scenario: The host process is killed while a component is activating and reconciles after it restarts
    Given the own-cloud command is run with "recovery-kill"
    And a PUT request to /_admin/apps/recovery-kill/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /recovery-kill/ecommerce/carts/basket/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku      | mug |
      | quantity | 4   |
    And the 2nd ordered request is executed
    And a 3rd ordered GET request to /_admin/apps/recovery-kill/scopes/ecommerce/components/slow
    And a 4th ordered GET request to /_admin/apps/recovery-kill
    And a 5th ordered GET request to /recovery-kill/ecommerce/carts/basket
    When the outage command is run with 'interrupt acceptance/features/appd/recovery/install-slow.json --once /_admin/apps/recovery-kill/scopes/ecommerce/components/slow:registrationCount=1'
    And the helper command is run with 'until /_admin/apps/recovery-kill settled=true quiet=true --within 60'
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the outage command's output has the following properties:
      | killed    | true |
      | restarted | true |
    And the response payload properties for 3rd ordered response are:
      | status            | active |
      | registrationCount | 2      |
    And the response payload properties for 4th ordered response are:
      | settled    | true |
      | quiet      | true |
      | violations | []   |
    And the response payload properties for 5th ordered response are:
      | lines[0].sku              | mug       |
      | lines[0].quantity         | 4         |
      | totals.subtotal           | 4800      |
      | totals.discounts[1].label | Second    |
      | totals.discounts[2]       | undefined |
