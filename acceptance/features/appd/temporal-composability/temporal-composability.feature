Feature: Temporal composability
  Every effect a component has on the application is recorded as that component's. Removing
  the component reverses exactly those effects, whatever was installed before or after it.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: Removing one promotion reverses its adjustment and leaves the other's
    Given a PUT request to /_admin/apps/temporal-promotions/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/temporal-promotions/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact          | promotion@1.0.0 |
      | name              | summer-sale     |
      | config.label      | Summer sale     |
      | config.percentOff | 10              |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /_admin/apps/temporal-promotions/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact          | promotion@1.0.0 |
      | name              | clearance       |
      | config.label      | Clearance       |
      | config.percentOff | 20              |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /temporal-promotions/ecommerce/quotes
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    And the 4th ordered request is executed
    And a 5th ordered DELETE request to /_admin/apps/temporal-promotions/scopes/ecommerce/components/summer-sale
    And a 6th ordered GET request to /_admin/apps/temporal-promotions/scopes/ecommerce/components/summer-sale
    And a 7th ordered GET request to /_admin/apps/temporal-promotions/scopes/ecommerce/components/clearance
    And a 8th ordered POST request to /temporal-promotions/ecommerce/quotes
    And a request payload using an application/json empty content template for 8th ordered request
    And the request payload properties for 8th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    And the 8th ordered request is executed
    Then the response payload properties for 4th ordered response are:
      | subtotal | 10000 |
      | discount | 3000  |
      | total    | 7000  |
    And the 5th ordered response status code is 200
    And the 6th ordered response status code is 404
    And the response payload properties for 7th ordered response are:
      | status                      | active                |
      | registrationCount           | 1                     |
      | registrations[0].capability | ecommerce/cap:pricing |
      | registrations[0].operation  | adjustment            |
    And the response payload properties for 8th ordered response are:
      | discounts[0].label | Clearance           |
      | discounts[0].by    | ecommerce/clearance |
      | discounts[1]       | undefined           |
      | total              | 8000                |

  Scenario: Removing shipping withdraws its routes and registrations and nothing else
    Given a PUT request to /_admin/apps/temporal-shipping/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/temporal-shipping/structure
    And the 2nd ordered request is executed
    And a 3rd ordered DELETE request to /_admin/apps/temporal-shipping/scopes/ecommerce/components/shipping
    And a 4th ordered GET request to /_admin/apps/temporal-shipping/structure
    And a 5th ordered GET request to /temporal-shipping/ecommerce/checkout/some-cart/options
    And a 6th ordered POST request to /temporal-shipping/ecommerce/shipments/some-order/ship
    And a 7th ordered GET request to /temporal-shipping/ecommerce/products
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | summary.components    | 9  |
      | summary.active        | 9  |
      | summary.routes        | 22 |
      | summary.registrations | 2  |
    And the response payload properties for 4th ordered response are:
      | quiet                 | true |
      | summary.components    | 8    |
      | summary.active        | 8    |
      | summary.routes        | 20   |
      | summary.registrations | 0    |
    And the response payload property fulfillment is '[]' for 5th ordered response
    And the 6th ordered response status code is 404
    And the response payload property error.code is 'NO_ROUTE' for 6th ordered response
    And the 7th ordered response status code is 200
    And the response header x-served-by is 'catalog@1.0.0' for 7th ordered response
