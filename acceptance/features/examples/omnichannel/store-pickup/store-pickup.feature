Feature: Buy online, pick up in store
  Nothing in checkout, orders or the store's fulfillment knows about store pickup. The feature
  exists while the store-pickup component's requirements are met in a store, and its lifecycle
  policy is explicit: an order that has been paid for stays collectable even if the feature is
  withdrawn, because the component drains before it leaves.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A customer pays online for an order to collect in store
    Given a PUT request to /_admin/apps/pickup-order/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-and-one-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /pickup-order/store-001/inventory/tee/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /pickup-order/ecommerce/carts/basket/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku      | tee |
      | quantity | 2   |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /pickup-order/ecommerce/checkout/basket
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | pickup-1         |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
      | customer.email | ada@example.com  |
    And the request header x-subject is 'cust-41c7' for 4th ordered request
    And a 5th ordered GET request to /pickup-order/store-001/inventory/tee
    And a 6th ordered GET request to /pickup-order/store-001/fulfillment/pickup-1
    And a 7th ordered GET request to /pickup-order/ecommerce/notifications/cust-41c7
    And a 8th ordered GET request to /_admin/apps/pickup-order/scopes/store-001/components/store-pickup
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    And the 8th ordered request is executed
    Then the 4th ordered response status code is 201
    And the response payload properties for 4th ordered response are:
      | id                   | pickup-1         |
      | status               | paid             |
      | fulfillment.method   | pickup-store-001 |
      | fulfillment.kind     | pickup           |
      | fulfillment.location | store-001        |
      | totals.total         | 5000             |
    And the response payload properties for 5th ordered response are:
      | onHand    | 5 |
      | reserved  | 2 |
      | available | 3 |
    And the response payload property status is 'to-pick' for 6th ordered response
    And the response payload property customer.id is 'cust-41c7' for 4th ordered response
    And the response payload properties for 7th ordered response are:
      | recipient           | cust-41c7                                                           |
      | messages[0].subject | We have your order. We will tell you when it is ready at store-001. |
      | messages[0].email   | ada@example.com                                                     |
    And the response payload property obligations is '["pickup-1"]' for 8th ordered response

  Scenario: The store hands the order over
    Given a PUT request to /_admin/apps/pickup-collect/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-and-one-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /pickup-collect/store-001/inventory/tee/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /pickup-collect/ecommerce/carts/basket/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku      | tee |
      | quantity | 2   |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /pickup-collect/ecommerce/checkout/basket
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | pickup-2         |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
      | customer.email | bo@example.com   |
    And the 4th ordered request is executed
    And a 5th ordered POST request to /pickup-collect/store-001/fulfillment/pickup-2/ready
    And the 5th ordered request is executed
    And a 6th ordered POST request to /pickup-collect/store-001/pickup/confirm
    And a request payload using an application/json empty content template for 6th ordered request
    And the request payload properties for 6th ordered request are:
      | orderId | pickup-2 |
    And a 7th ordered GET request to /pickup-collect/ecommerce/orders/pickup-2
    And a 8th ordered GET request to /pickup-collect/store-001/inventory/tee
    And a 9th ordered GET request to /_admin/apps/pickup-collect/scopes/store-001/components/store-pickup
    When the 6th ordered request is executed
    And the 7th ordered request is executed
    And the 8th ordered request is executed
    And the 9th ordered request is executed
    Then the response payload property status is 'ready' for 5th ordered response
    And the 6th ordered response status code is 200
    And the response payload properties for 7th ordered response are:
      | status            | picked-up        |
      | open              | false            |
      | history[1].status | ready-for-pickup |
      | history[2].status | picked-up        |
    And the response payload properties for 8th ordered response are:
      | onHand   | 3 |
      | reserved | 0 |
    And the response payload properties for 9th ordered response are:
      | status      | active |
      | obligations | []     |

  Scenario: Store pickup removed while an order waits is no longer offered but the order can still be collected
    Given a PUT request to /_admin/apps/pickup-drain/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-and-one-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /pickup-drain/store-001/inventory/tee/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /pickup-drain/ecommerce/carts/basket/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | tee |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /pickup-drain/ecommerce/checkout/basket
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | pickup-3         |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
      | customer.email | cy@example.com   |
    And the 4th ordered request is executed
    And a 5th ordered DELETE request to /_admin/apps/pickup-drain/scopes/store-001/components/store-pickup
    And a 6th ordered GET request to /_admin/apps/pickup-drain/scopes/store-001/components/store-pickup
    And a 7th ordered GET request to /pickup-drain/ecommerce/checkout/basket/options
    And a 8th ordered POST request to /pickup-drain/store-001/fulfillment/pickup-3/ready
    And a 9th ordered POST request to /pickup-drain/store-001/pickup/confirm
    And a request payload using an application/json empty content template for 9th ordered request
    And the request payload properties for 9th ordered request are:
      | orderId | pickup-3 |
    And a 10th ordered GET request to /_admin/apps/pickup-drain/scopes/store-001/components/store-pickup
    And a 11th ordered POST request to /pickup-drain/store-001/pickup/confirm
    And a request payload using an application/json empty content template for 11th ordered request
    And the request payload properties for 11th ordered request are:
      | orderId | pickup-3 |
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    And the 8th ordered request is executed
    And the 9th ordered request is executed
    And the 10th ordered request is executed
    And the 11th ordered request is executed
    Then the 5th ordered response status code is 200
    And the response payload property components['store-001/store-pickup'] is 'draining' for 5th ordered response
    And the response payload properties for 6th ordered response are:
      | status                     | draining                                                                        |
      | obligations                | ["pickup-3"]                                                                    |
      | registrationCount          | 2                                                                               |
      | registrations[0].operation | workflow                                                                        |
      | registrations[1].operation | listener                                                                        |
      | routes                     | ["store-001/route:GET /pickup/waiting", "store-001/route:POST /pickup/confirm"] |
    And the response payload properties for 7th ordered response are:
      | fulfillment[0].method | shipping  |
      | fulfillment[1]        | undefined |
    And the 8th ordered response status code is 200
    And the 9th ordered response status code is 200
    And the response payload property status is 'picked-up' for 9th ordered response
    And the 10th ordered response status code is 404
    And the 11th ordered response status code is 404
    And the response payload property error.code is 'NO_ROUTE' for 11th ordered response

  Scenario: A new pickup order is refused once store pickup has been withdrawn
    Given a PUT request to /_admin/apps/pickup-refuse/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-and-one-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /pickup-refuse/store-001/inventory/tee/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /pickup-refuse/ecommerce/carts/basket/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | tee |
    And the 3rd ordered request is executed
    And a 4th ordered DELETE request to /_admin/apps/pickup-refuse/scopes/store-001/components/store-pickup
    And the 4th ordered request is executed
    And a 5th ordered POST request to /pickup-refuse/ecommerce/checkout/basket
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
    And a 6th ordered GET request to /pickup-refuse/store-001/inventory/tee
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    Then the 5th ordered response status code is 409
    And the response payload property error.message is "This way of getting your order is not offered any more. Please choose another." for 5th ordered response
    And the response payload property reserved is 0 for 6th ordered response

  Scenario: A forced removal abandons the orders still waiting and says which
    Given a PUT request to /_admin/apps/pickup-force/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-and-one-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /pickup-force/store-001/inventory/tee/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /pickup-force/ecommerce/carts/basket/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | tee |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /pickup-force/ecommerce/checkout/basket
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | pickup-4         |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
    And the 4th ordered request is executed
    And a 5th ordered DELETE request to /_admin/apps/pickup-force/scopes/store-001/components/store-pickup?force=true
    And a 6th ordered GET request to /_admin/apps/pickup-force/scopes/store-001/components/store-pickup
    And a 7th ordered GET request to /pickup-force/ecommerce/orders/pickup-4
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    Then the 5th ordered response status code is 200
    And the response payload property abandoned['store-001/store-pickup'] is '["pickup-4"]' for 5th ordered response
    And the 6th ordered response status code is 404
    And the response payload properties for 7th ordered response are:
      | id     | pickup-4 |
      | status | paid     |
