Feature: Reactive dependencies
  A component is installed when someone asks for it and runs when what it requires is there.
  Buy online, pick up in store needs checkout, orders, stock reservations, the store's own
  fulfillment and notifications. Nobody tells it when those arrive or leave.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: Store pickup installed before its dependencies stays inactive
    Given a POST request to /_admin/apps/reactive-early/scopes/store-001/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | store-pickup@1.0.0 |
    And a 2nd ordered GET request to /_admin/apps/reactive-early/scopes/store-001/components/store-pickup
    When the request is executed
    And the 2nd ordered request is executed
    Then the response status code is 201
    And the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | status            | pending                                                                            |
      | waitingFor        | ["checkout","inventory.reservations","notifications","orders","store.fulfillment"] |
      | registrationCount | 0                                                                                  |
      | routes            | []                                                                                 |

  Scenario: Store pickup activates by itself once its dependencies are installed
    Given a POST request to /_admin/apps/reactive-late/scopes/store-001/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | store-pickup@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/reactive-late/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-and-one-store.json resource for 2nd ordered request
    And a 3rd ordered GET request to /_admin/apps/reactive-late/scopes/store-001/components/store-pickup
    And a 4th ordered GET request to /reactive-late/ecommerce/checkout/any-cart/options
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 3rd ordered response are:
      | status             | active                                                                          |
      | dependsOn.checkout | ecommerce/online-checkout                                                       |
      | dependsOn.orders   | ecommerce/orders                                                                |
      | registrationCount  | 3                                                                               |
      | routes             | ["store-001/route:GET /pickup/waiting", "store-001/route:POST /pickup/confirm"] |
    And the response payload properties for 4th ordered response are:
      | fulfillment[1].method    | pickup-store-001       |
      | fulfillment[1].label     | Pick up at store-001   |
      | fulfillment[1].offeredBy | store-001/store-pickup |

  Scenario: Store pickup stops being offered when a capability it requires is removed
    Given a PUT request to /_admin/apps/reactive-loss/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-and-one-store.json resource
    And the request is executed
    And a 2nd ordered DELETE request to /_admin/apps/reactive-loss/scopes/store-001/components/store-fulfillment
    And a 3rd ordered GET request to /_admin/apps/reactive-loss/scopes/store-001/components/store-pickup
    And a 4th ordered GET request to /reactive-loss/ecommerce/checkout/any-cart/options
    And a 5th ordered GET request to /_admin/apps/reactive-loss/scopes/ecommerce/components/shipping
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 3rd ordered response are:
      | status            | pending               |
      | waitingFor        | ["store.fulfillment"] |
      | registrationCount | 0                     |
    And the response payload properties for 4th ordered response are:
      | fulfillment[0].method | shipping  |
      | fulfillment[1]        | undefined |
    And the response payload properties for 5th ordered response are:
      | status            | active |
      | registrationCount | 2      |
