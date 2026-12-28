Feature: Failed activation
  An activation either completes or leaves nothing behind. The faulty component registers a
  price adjustment with pricing and a fulfillment method with checkout, then raises.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A component that fails while activating leaves none of its registrations behind
    Given a PUT request to /_admin/apps/failing/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /failing/ecommerce/carts/mine/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku      | tee |
      | quantity | 2   |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /_admin/apps/failing/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact | faulty@1.0.0 |
    And a 4th ordered GET request to /_admin/apps/failing/scopes/ecommerce/components/faulty
    And a 5th ordered GET request to /_admin/apps/failing
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 3rd ordered response status code is 201
    And the response payload properties for 3rd ordered response are:
      | settled                         | true   |
      | components['ecommerce/faulty']  | failed |
      | components['ecommerce/pricing'] | active |
    And the response payload properties for 4th ordered response are:
      | status            | failed                          |
      | failure.message   | could not reach the drone fleet |
      | failure.reverted  | 2                               |
      | registrationCount | 0                               |
      | routes            | []                              |
    And the response payload properties for 5th ordered response are:
      | quiet      | true |
      | violations | []   |

  Scenario: The rest of the application keeps working beside a failed component
    Given a PUT request to /_admin/apps/failing-beside/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /failing-beside/ecommerce/carts/mine/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku      | tee |
      | quantity | 2   |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /_admin/apps/failing-beside/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact | faulty@1.0.0 |
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /failing-beside/ecommerce/checkout/mine/options
    And a 5th ordered GET request to /failing-beside/ecommerce/faulty
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 4th ordered response status code is 200
    And the response payload properties for 4th ordered response are:
      | cart.totals.discounts | []        |
      | cart.totals.total     | 5000      |
      | fulfillment[0].method | shipping  |
      | fulfillment[1]        | undefined |
    And the 5th ordered response status code is 404
    And the response payload property error.code is 'NO_ROUTE' for 5th ordered response
