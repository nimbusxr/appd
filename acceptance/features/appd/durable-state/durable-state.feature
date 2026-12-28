Feature: Durable state
  Business state belongs to the business entity, not to the code that currently implements it.
  A cart is the entity cart/{id}. Cart 2.0.0 adds an item count and a note and declares that it
  reads carts stored by 1.0.0.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |

  Scenario: A cart keeps its contents when the cart component is replaced
    Given a PUT request to /_admin/apps/durable-replace/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /durable-replace/ecommerce/carts/basket/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku      | tee |
      | quantity | 2   |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /durable-replace/ecommerce/carts/basket/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | mug |
    And the 3rd ordered request is executed
    And a 4th ordered PUT request to /_admin/apps/durable-replace/scopes/ecommerce/components/cart
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | artifact | cart@2.0.0 |
    And a 5th ordered GET request to /durable-replace/ecommerce/carts/basket
    And a 6th ordered GET request to /_admin/apps/durable-replace/entities/ecommerce/cart/basket
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    Then the response header x-served-by is 'cart@1.0.0' for 3rd ordered response
    And the response payload property itemCount is undefined for 3rd ordered response
    And the 4th ordered response status code is 200
    And the response header x-served-by is 'cart@2.0.0' for 5th ordered response
    And the response payload properties for 5th ordered response are:
      | lines[0].sku      | mug  |
      | lines[0].quantity | 1    |
      | lines[1].sku      | tee  |
      | lines[1].quantity | 2    |
      | totals.total      | 6200 |
      | itemCount         | 3    |
    And the response payload properties for 6th ordered response are:
      | owner.artifact | cart@2.0.0 |
      | owner.schema   | 1          |

  Scenario: A cart is still there after the cart component is removed and installed again
    Given a PUT request to /_admin/apps/durable-remove/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /durable-remove/ecommerce/carts/basket/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku      | bottle |
      | quantity | 3      |
    And the 2nd ordered request is executed
    And a 3rd ordered DELETE request to /_admin/apps/durable-remove/scopes/ecommerce/components/cart
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /durable-remove/ecommerce/carts/basket
    And the 4th ordered request is executed
    And a 5th ordered POST request to /_admin/apps/durable-remove/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | artifact | cart@1.0.0 |
    And a 6th ordered GET request to /durable-remove/ecommerce/carts/basket
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    Then the response payload property components['ecommerce/online-checkout'] is 'pending' for 3rd ordered response
    And the 4th ordered response status code is 404
    And the 5th ordered response status code is 201
    And the response payload property components['ecommerce/online-checkout'] is 'active' for 5th ordered response
    And the 6th ordered response status code is 200
    And the response payload properties for 6th ordered response are:
      | lines[0].sku      | bottle |
      | lines[0].quantity | 3      |
      | totals.total      | 5400   |

  Scenario: An order and its payment outlive the replacement of the payments component
    Given a PUT request to /_admin/apps/durable-order/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered PUT request to /durable-order/ecommerce/inventory/online/tee
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | onHand | 10 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /durable-order/ecommerce/carts/basket/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku      | tee |
      | quantity | 2   |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /durable-order/ecommerce/checkout/basket
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | order-1         |
      | fulfillment    | shipping        |
      | payment.method | card            |
      | customer.email | ada@example.com |
    And the 4th ordered request is executed
    And a 5th ordered PUT request to /_admin/apps/durable-order/scopes/ecommerce/components/payments
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | artifact | payments@2.0.0 |
    And a 6th ordered GET request to /durable-order/ecommerce/orders/order-1
    And a 7th ordered POST request to /durable-order/ecommerce/shipments/order-1/ship
    And a 8th ordered GET request to /durable-order/ecommerce/inventory/online/tee
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    And the 8th ordered request is executed
    And the helper command is run with 'send acceptance/features/appd/durable-state/its-payment.json'
    Then the 4th ordered response status code is 201
    And the response payload properties for 6th ordered response are:
      | id                 | order-1  |
      | status             | paid     |
      | totals.total       | 5500     |
      | fulfillment.method | shipping |
    And the response payload property status is 'shipped' for 7th ordered response
    And the response payload properties for 8th ordered response are:
      | onHand   | 8 |
      | reserved | 0 |
    And the helper command's output has the following properties:
      | payment.status         | 200      |
      | payment.body.orderId   | order-1  |
      | payment.body.amount    | 5500     |
      | payment.body.status    | captured |
      | payment.body.processor | sim-1    |
      | payment.body.servedBy  | sim-2    |

  Scenario: A record that was only looked at is the next version's, however long nobody asked for it
    Given a PUT request to /_admin/apps/durable-looked/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /durable-looked/main/cloakroom/hook/seven?by=now
    And the 2nd ordered request is executed
    And the helper command is run with 'until /durable-looked/main/cloakroom/hook/eight?by=now by=cloakroom@1.0.0 --steady 12'
    And a 3rd ordered PUT request to /_admin/apps/durable-looked/scopes/main/components/cloakroom
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload property artifact is "cloakroom@2.1.0" for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /durable-looked/main/cloakroom/hook/seven?by=now
    When the 4th ordered request is executed
    Then the response payload property by is "cloakroom@1.0.0" for 2nd ordered response
    And the response payload property by is "cloakroom@2.1.0" for 4th ordered response
