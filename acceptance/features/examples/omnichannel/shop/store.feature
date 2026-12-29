Feature: A store's own devices
  A store is a scope of the same application. Its staff carry a handheld and work a register,
  each a shell of the design system team's that the store's teams fill: the pickup team's
  orders to put together, the register team's POS, the returns team's refunds. The store
  reads the shop's orders and catalog because it imports them; nothing was copied.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: Staff sign in at the handheld with a badge
    Given a PUT request to /_admin/apps/store-badge/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the handheld web app with the following properties:
      | url    | ${sys:host.url}/store-badge/store-001 |
      | device | iPhone 15                             |
    And the "/handheld" page is opened
    And the page shows "Start your shift"
    And the page does not show "Pickup orders"
    And the "Badge number" field is filled with '"1001"'
    And the "PIN" field is filled with '"2468"'
    When the "Sign in" button is clicked
    Then the page shows "Pickup orders"
    And the page shows "No orders waiting"
    And the "Maya" link is shown

  Scenario: A wrong PIN lets nobody in
    Given a PUT request to /_admin/apps/store-pin/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the handheld web app with the following properties:
      | url    | ${sys:host.url}/store-pin/store-001 |
      | device | iPhone 15                           |
    And the "/handheld" page is opened
    And the "Badge number" field is filled with '"1001"'
    And the "PIN" field is filled with '"0000"'
    When the "Sign in" button is clicked
    Then the page shows "that badge and PIN do not match"
    And the page shows "Start your shift"

  Scenario: Nothing somebody typed is still there for whoever takes the handheld after them
    Given a PUT request to /_admin/apps/store-typed/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the handheld web app with the following properties:
      | url    | ${sys:host.url}/store-typed/store-001 |
      | device | iPhone 15                             |
    And the "/handheld" page is opened
    And the "Badge number" field is filled with '"1001"'
    And the "PIN" field is filled with '"2468"'
    And the "Sign in" button is clicked
    And the "Maya" link is clicked
    When the "Sign out" button is clicked
    And the page shows "Start your shift"
    Then the "Badge number" field has the value '""'
    And the "PIN" field has the value '""'

  Scenario: An order is put together by scanning and handed over by the customer's code
    Given a PUT request to /_admin/apps/store-pick/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /store-pick/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /store-pick/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /store-pick/ecommerce/checkout/acct_7f3a9c2e41b8d605
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | collect-1        |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
      | customer.name  | Ada Lovelace     |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And the 4th ordered request is executed
    And a 5th ordered GET request to /store-pick/ecommerce/orders/collect-1
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 5th ordered request
    And a 6th ordered GET request to /store-pick/store-001/inventory/mug
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request
    And the handheld web app with the following properties:
      | url                                                      | ${sys:host.url}/store-pick/store-001 |
      | device                                                   | iPhone 15                            |
      | local storage.appd:store-pick/store-001/handheld:session | key-maya-70c3e9d2                    |
    And the "/handheld" page is opened
    And the "Order collect-1" link is clicked
    And the page shows "For Ada Lovelace"
    And the "Scan an item" button is clicked
    And the "Code" field is filled with '"0490001000077"'
    And the "Use code" button is clicked
    And the page shows "Picked Matte Stoneware Mug"
    And the "Ready for pickup" button is clicked
    And the page shows "Ready. Waiting for the customer."
    And the "Scan the customer's code" button is clicked
    And the "Code" field is filled with "collect-1"
    When the "Use code" button is clicked
    And the page shows "Handed over. The order is complete."
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    Then the page shows "No orders waiting"
    And the response payload property status is 'picked-up' for 5th ordered response
    And the response payload properties for 6th ordered response are:
      | onHand   | 4 |
      | reserved | 0 |

  Scenario: Something that is not in the order cannot be picked for it
    Given a PUT request to /_admin/apps/store-wrong/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /store-wrong/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /store-wrong/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /store-wrong/ecommerce/checkout/acct_7f3a9c2e41b8d605
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | collect-2        |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And the 4th ordered request is executed
    And a 5th ordered POST request to /store-wrong/store-001/pick/collect-2
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | code | "0490001000015" |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request
    And a 6th ordered GET request to /store-wrong/store-001/fulfillment/collect-2
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    Then the 5th ordered response status code is 409
    And the response payload property error.message is 'order collect-2 has no "tee"' for 5th ordered response
    And the response payload property lines[0].picked is undefined for 6th ordered response

  Scenario: A sale is rung up at the register from a basket the cart team's component keeps
    Given a PUT request to /_admin/apps/store-pos/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /store-pos/store-001/inventory/tee/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /store-pos/store-001/registers/pos-1/open
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /_admin/apps/store-pos/entities/store-001/cart/pos-1
    And a 5th ordered GET request to /store-pos/store-001/inventory/tee
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request
    And the register web app with the following properties:
      | url                                                     | ${sys:host.url}/store-pos/store-001 |
      | viewport                                                | 1180x820                            |
      | local storage.appd:store-pos/store-001/register:session | key-maya-70c3e9d2                   |
    And the "/register" page is opened
    And the "Add Everyday Crew Tee" button is clicked
    And the page shows "$27.18"
    And the "Cash" option is chosen
    When the "Take payment" button is clicked
    And the page shows "Sale complete."
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the page shows "This shift: 1 sales, $27.18"
    And the page shows "Ready for the next customer"
    And the response payload property owner.artifact is 'cart@1.0.0' for 4th ordered response
    And the response payload property onHand is '4' for 5th ordered response

  Scenario: Something bought online is taken back at the register
    Given a PUT request to /_admin/apps/store-return/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /store-return/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | onHand | 10 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /store-return/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku      | mug |
      | quantity | 2   |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /store-return/ecommerce/checkout/acct_7f3a9c2e41b8d605
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | back-1       |
      | fulfillment    | shipping     |
      | payment.method | card         |
      | customer.name  | Ada Lovelace |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And the 4th ordered request is executed
    And a 5th ordered GET request to /store-return/ecommerce/orders/back-1
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 5th ordered request
    And a 6th ordered GET request to /store-return/store-001/inventory/mug
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request
    And the register web app with the following properties:
      | url                                                        | ${sys:host.url}/store-return/store-001 |
      | viewport                                                   | 1180x820                               |
      | local storage.appd:store-return/store-001/register:session | key-maya-70c3e9d2                      |
    And the "/register" page is opened
    And the "Returns" link is clicked
    And the "Scan the order code" button is clicked
    And the "Code" field is filled with "back-1"
    And the "Use code" button is clicked
    And the page shows "Bought online · Ada Lovelace"
    When the "Return 1 Matte Stoneware Mug" button is clicked
    And the page shows "Refunded, and back on the shelf."
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    Then the page shows "Bought 2 · 1 returned"
    And the page shows "$13.05"
    And the response payload properties for 5th ordered response are:
      | history[1].event.type     | return    |
      | history[1].event.refunded | 1305      |
      | history[1].event.at       | store-001 |
    And the response payload property onHand is '1' for 6th ordered response

  Scenario: No more of a line can come back than was bought
    Given a PUT request to /_admin/apps/store-twice/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /store-twice/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | onHand | 10 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /store-twice/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /store-twice/ecommerce/checkout/acct_7f3a9c2e41b8d605
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | back-2   |
      | fulfillment    | shipping |
      | payment.method | card     |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And the 4th ordered request is executed
    And a 5th ordered POST request to /store-twice/store-001/returns
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | orderId  | back-2 |
      | sku      | mug    |
      | quantity | 1      |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request
    And the 5th ordered request is executed
    And a 6th ordered POST request to /store-twice/store-001/returns
    And a request payload using an application/json empty content template for 6th ordered request
    And the request payload properties for 6th ordered request are:
      | orderId  | back-2 |
      | sku      | mug    |
      | quantity | 1      |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request
    When the 6th ordered request is executed
    Then the 6th ordered response status code is 409
    And the response payload property error.message is 'order back-2 has 0 of "mug" left to return' for 6th ordered response
