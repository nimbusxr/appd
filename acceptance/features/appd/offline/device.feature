Feature: A person's device goes on working when it cannot reach the origin
  Each component's manifest says whether it may run somewhere besides the origin. Those embedded
  in a device run there, in the same WebAssembly, against a copy of the stored state the device's
  own reads touch. While the origin can be reached the device is only a pipe to it. When it
  cannot, what is embedded in the device answers by itself, and what the person does is kept.
  When the origin is back that is sent first, before the device asks for anything else.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 3m                |

  Scenario: A bag is read and added to on the device while the origin cannot be reached
    Given a PUT request to /_admin/apps/off-bag/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/off-bag on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | off-bag         |
    And the request is executed on edge
    And a 2nd ordered POST request to /@off-bag/off-bag/ecommerce/carts/acct_7f3a9c2e41b8d605/items on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload property sku is "backpack" for 2nd ordered request on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/off-bag/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/off-bag/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /@off-bag/off-bag/ecommerce/carts/acct_7f3a9c2e41b8d605/items on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | sku      | bottle |
      | quantity | 2      |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 5th ordered request on edge
    And a 2nd ordered GET request to /off-bag/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    When the 5th ordered request is executed on edge
    And the 2nd ordered request is executed
    Then the 5th ordered response status code is 201 on edge
    And the response payload properties for 5th ordered response on edge are:
      | lines[0].sku      | backpack         |
      | lines[1].sku      | bottle           |
      | lines[1].quantity | 2                |
      | added.name        | Aluminium Bottle |
    And the response header x-served-by is "cart@1.0.0" for 5th ordered response on edge
    And the response header x-appd-offline is '"true"' for 5th ordered response on edge
    And the response header x-appd-pending matches ^[0-9a-f-]{36}$ for 5th ordered response on edge
    And the response payload property lines[0].sku is "backpack" for 2nd ordered response
    And the response payload property lines[1] is undefined for 2nd ordered response

  Scenario: An order placed while cut off is placed when the origin is back
    Given a PUT request to /_admin/apps/off-order/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /off-order/ecommerce/inventory/online/tee
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | onHand | 10 |
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/off-order on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | off-order       |
    And the request is executed on edge
    And a 2nd ordered POST request to /@off-order/off-order/ecommerce/carts/acct_7f3a9c2e41b8d605/items on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload property sku is "tee" for 2nd ordered request on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/off-order/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@off-order/off-order/ecommerce/checkout/acct_7f3a9c2e41b8d605 on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | reference      | off-order-1 |
      | fulfillment    | shipping    |
      | payment.method | card        |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And the 4th ordered response status code is 202 on edge
    And the response payload properties for 4th ordered response on edge are:
      | pending | true |
    And a 5th ordered POST request to /_edge/nodes/off-order/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | true |
    And a 6th ordered GET request to /_edge/nodes/off-order/outbox on edge
    And a 3rd ordered GET request to /off-order/ecommerce/orders/off-order-1
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    When the 5th ordered request is executed on edge
    And the 6th ordered request is executed on edge
    And the 3rd ordered request is executed
    Then the response payload properties for 5th ordered response on edge are:
      | link           | up |
      | outbox.pending | 0  |
      | outbox.applied | 1  |
    And the response payload properties for 6th ordered response on edge are:
      | requests[0].path      | /checkout/acct_7f3a9c2e41b8d605 |
      | requests[0].ran       | false                           |
      | requests[0].state     | applied                         |
      | requests[0].answer.id | off-order-1                     |
    And the 3rd ordered response status code is 200
    And the response payload properties for 3rd ordered response are:
      | id             | off-order-1           |
      | customer.id    | acct_7f3a9c2e41b8d605 |
      | lines[0].sku   | tee                   |
      | payment.method | card                  |

  Scenario: Whoever asks again for what was kept hears what became of it
    Given a PUT request to /_admin/apps/off-heard/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /off-heard/ecommerce/inventory/online/tee
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | onHand | 10 |
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/off-heard on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | off-heard       |
    And the request is executed on edge
    And a 2nd ordered POST request to /@off-heard/off-heard/ecommerce/carts/acct_7f3a9c2e41b8d605/items on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload property sku is "tee" for 2nd ordered request on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/off-heard/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@off-heard/off-heard/ecommerce/checkout/acct_7f3a9c2e41b8d605 on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | reference      | off-heard-1 |
      | fulfillment    | shipping    |
      | payment.method | card        |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request on edge
    And the request header idempotency-key is "off-heard-key" for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And the 4th ordered response status code is 202 on edge
    And a 5th ordered POST request to /_edge/nodes/off-heard/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | true |
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /@off-heard/off-heard/ecommerce/checkout/acct_7f3a9c2e41b8d605 on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload properties for 6th ordered request on edge are:
      | reference      | off-heard-1 |
      | fulfillment    | shipping    |
      | payment.method | card        |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 6th ordered request on edge
    And the request header idempotency-key is "off-heard-key" for 6th ordered request on edge
    And a 3rd ordered GET request to /off-heard/ecommerce/orders
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    When the 6th ordered request is executed on edge
    And the 3rd ordered request is executed
    Then the 6th ordered response status code is 201 on edge
    And the response payload properties for 6th ordered response on edge are:
      | id     | off-heard-1 |
      | status | paid        |
    And the response payload properties for 3rd ordered response are:
      | orders[0].id | off-heard-1 |
      | orders[1]    | undefined   |

  Scenario: What the origin refuses when it is back is kept, on the device and at the origin
    Given a PUT request to /_admin/apps/off-refused/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/off-refused on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | off-refused     |
    And the request is executed on edge
    And a 2nd ordered POST request to /@off-refused/off-refused/ecommerce/carts/acct_7f3a9c2e41b8d605/items on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload property sku is "mug" for 2nd ordered request on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/off-refused/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@off-refused/off-refused/ecommerce/checkout/acct_7f3a9c2e41b8d605 on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | reference      | off-refused-1 |
      | fulfillment    | by-balloon    |
      | payment.method | card          |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/off-refused/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | true |
    And a 6th ordered GET request to /_edge/nodes/off-refused/outbox on edge
    And a 2nd ordered GET request to /_admin/apps/off-refused/claims
    And a 3rd ordered GET request to /off-refused/ecommerce/orders/off-refused-1
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    When the 5th ordered request is executed on edge
    And the 6th ordered request is executed on edge
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties for 5th ordered response on edge are:
      | outbox.pending | 0 |
      | outbox.refused | 1 |
    And the response payload properties for 6th ordered response on edge are:
      | requests[0].state  | refused                                                                        |
      | requests[0].status | 409                                                                            |
      | requests[0].reason | This way of getting your order is not offered any more. Please choose another. |
    And the response payload properties for 2nd ordered response are:
      | claims[0].state   | refused                                                                        |
      | claims[0].subject | acct_7f3a9c2e41b8d605                                                          |
      | claims[0].scope   | ecommerce                                                                      |
      | claims[0].method  | POST                                                                           |
      | claims[0].path    | /checkout/acct_7f3a9c2e41b8d605                                                |
      | claims[0].reason  | This way of getting your order is not offered any more. Please choose another. |
      | claims[1]         | undefined                                                                      |
    And the 3rd ordered response status code is 404

  Scenario: What is not embedded in the device says it cannot be reached, and answers nothing
    Given a PUT request to /_admin/apps/off-absent/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/off-absent on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | off-absent      |
    And the request is executed on edge
    And a 2nd ordered GET request to /@off-absent/off-absent/ecommerce/carts/acct_7f3a9c2e41b8d605 on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/off-absent/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/off-absent/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered GET request to /@off-absent/off-absent/ecommerce/checkout/acct_7f3a9c2e41b8d605/options on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 5th ordered request on edge
    When the 5th ordered request is executed on edge
    Then the 5th ordered response status code is 503 on edge
    And the response payload properties for 5th ordered response on edge are:
      | error.code    | OFFLINE                                                                               |
      | error.message | ecommerce/online-checkout does not run on this node, and the origin cannot be reached |

  Scenario: A stock level the device has no copy of is not shown as none
    Given a PUT request to /_admin/apps/off-nocopy/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/off-nocopy on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | off-nocopy      |
    And the request is executed on edge
    And a 2nd ordered GET request to /@off-nocopy/off-nocopy/ecommerce/carts/acct_7f3a9c2e41b8d605 on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/off-nocopy/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/off-nocopy/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered GET request to /@off-nocopy/off-nocopy/ecommerce/inventory/online/kettle on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 5th ordered request on edge
    When the 5th ordered request is executed on edge
    Then the 5th ordered response status code is 503 on edge
    And the response payload properties for 5th ordered response on edge are:
      | error.code    | OFFLINE                                          |
      | error.message | inventory/online/kettle is not held on this node |

  Scenario: Someone the device never met while it could reach the origin is given nothing, and not told to sign in
    Given a PUT request to /_admin/apps/off-nobody/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/off-nobody on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | off-nobody      |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/off-nobody/link on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | up | false |
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@off-nobody/off-nobody/ecommerce/carts/acct_7f3a9c2e41b8d605 on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request on edge
    When the 3rd ordered request is executed on edge
    Then the 3rd ordered response status code is 503 on edge
    And the response payload property error.code is "OFFLINE" for 3rd ordered response on edge

  Scenario: A request that says it was made at a node, without that node's signature, is refused
    Given a PUT request to /_admin/apps/off-forged/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /off-forged/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property sku is "lamp" for 2nd ordered request
    And the request headers for 2nd ordered request are:
      | authorization | Bearer key-ada-5d0c81f3                      |
      | x-appd-replay | 0d6b1f1e-5a55-4c1b-9a53-3f5f7f2f9b11         |
      | x-appd-node   | uvQTPhXxy1W+cDJf0kJd9viyqTiwgswKCoTb/Bwe/So= |
    And a 3rd ordered GET request to /off-forged/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 400
    And the response payload property error.code is "BAD_REPLAY" for 2nd ordered response
    And the response payload property lines[0] is undefined for 3rd ordered response

  Scenario: The shop's web page, opened through a node, goes on working with no connection
    Given a PUT request to /_admin/apps/web-off/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/web-off on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | web-off         |
    And the request is executed on edge
    And the shop web app with the following properties:
      | url                                               | ${sys:edge.url}/@web-off/web-off/ecommerce |
      | local storage.appd:web-off/ecommerce/shop:session | key-ada-5d0c81f3                           |
    And the "/shop/product/mug" page is opened
    And the "Add Matte Stoneware Mug to bag" button is clicked
    And the "Bag (1)" link is shown
    And a 2nd ordered POST request to /_edge/nodes/web-off/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/web-off/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    When the "Add Matte Stoneware Mug to bag" button is clicked
    Then the "Bag (2)" link is shown
    And the page shows "Offline. 1 change will be sent when you are back."

  @asvs:14.3.1
  Scenario: Whoever signs out leaves nothing of theirs on their device
    Given a PUT request to /_admin/apps/off-leave/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/off-leave on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | off-leave       |
    And the request is executed on edge
    And a 2nd ordered POST request to /@off-leave/off-leave/ecommerce/carts/acct_7f3a9c2e41b8d605/items on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload property sku is "backpack" for 2nd ordered request on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/off-leave/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/off-leave/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/off-leave/leave on edge
    And a 6th ordered GET request to /@off-leave/off-leave/ecommerce/carts/acct_7f3a9c2e41b8d605 on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 6th ordered request on edge
    When the 5th ordered request is executed on edge
    And the 6th ordered request is executed on edge
    Then the 5th ordered response status code is 200 on edge
    And the response payload properties for 5th ordered response on edge are:
      | entities       | [] |
      | outbox.pending | 0  |
    And the response payload property components[0] matches ^ecommerce/.+$ for 5th ordered response on edge
    And the 6th ordered response status code is 503 on edge
    And the response payload property error.code is "OFFLINE" for 6th ordered response on edge

  Scenario: A component that is handed nobody has somebody who is signed in told that it takes a connection, not to sign in
    Given a PUT request to /_admin/apps/off-handed-nobody/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/off-handed-nobody on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}   |
      | app    | off-handed-nobody |
    And the request is executed on edge
    And a 2nd ordered POST request to /@off-handed-nobody/off-handed-nobody/ecommerce/carts/acct_7f3a9c2e41b8d605/items on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload property sku is "backpack" for 2nd ordered request on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/off-handed-nobody/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/off-handed-nobody/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/off-handed-nobody/leave on edge
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /@off-handed-nobody/off-handed-nobody/ecommerce/carts/acct_7f3a9c2e41b8d605/items on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload property sku is "bottle" for 6th ordered request on edge
    And the request header idempotency-key is 'off-handed-nobody-1' for 6th ordered request on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 6th ordered request on edge
    And a 7th ordered POST request to /@off-handed-nobody/off-handed-nobody/_together on edge
    And a request payload using an application/json empty content template for 7th ordered request on edge
    And the request payload properties for 7th ordered request on edge are:
      | scope          | ecommerce                          |
      | asks           | [{}]                               |
      | asks[0].method | POST                               |
      | asks[0].path   | /carts/acct_7f3a9c2e41b8d605/items |
      | asks[0].key    | off-handed-nobody-2                |
      | asks[0].body   | "{"sku":"tee"}"                    |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 7th ordered request on edge
    And a 8th ordered GET request to /@off-handed-nobody/off-handed-nobody/ecommerce/carts/acct_7f3a9c2e41b8d605 on edge
    And a 9th ordered GET request to /_edge/nodes/off-handed-nobody on edge
    When the 6th ordered request is executed on edge
    And the 7th ordered request is executed on edge
    And the 8th ordered request is executed on edge
    And the 9th ordered request is executed on edge
    Then the 6th ordered response status code is 503 on edge
    And the response payload property error.code is "OFFLINE" for 6th ordered response on edge
    And the response payload properties for 7th ordered response on edge are:
      | answers[0].status            | 503     |
      | answers[0].answer.error.code | OFFLINE |
    And the 8th ordered response status code is 401 on edge
    And the response payload property outbox.pending is 0 for 9th ordered response on edge

  @asvs:14.3.1
  Scenario: What someone did offline is sent before what is theirs is deleted
    Given a PUT request to /_admin/apps/off-leave-waits/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/off-leave-waits on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | off-leave-waits |
    And the request is executed on edge
    And a 2nd ordered POST request to /@off-leave-waits/off-leave-waits/ecommerce/carts/acct_7f3a9c2e41b8d605/items on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload property sku is "backpack" for 2nd ordered request on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/off-leave-waits/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/off-leave-waits/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /@off-leave-waits/off-leave-waits/ecommerce/carts/acct_7f3a9c2e41b8d605/items on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload property sku is "bottle" for 5th ordered request on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 5th ordered request on edge
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /_edge/nodes/off-leave-waits/leave on edge
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /_edge/nodes/off-leave-waits/link on edge
    And a request payload using an application/json empty content template for 7th ordered request on edge
    And the request payload properties for 7th ordered request on edge are:
      | up | true |
    And the 7th ordered request is executed on edge
    And a 8th ordered POST request to /_edge/nodes/off-leave-waits/link on edge
    And a request payload using an application/json empty content template for 8th ordered request on edge
    And the request payload properties for 8th ordered request on edge are:
      | up | false |
    And a 9th ordered GET request to /@off-leave-waits/off-leave-waits/ecommerce/carts/acct_7f3a9c2e41b8d605 on edge
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 9th ordered request on edge
    And a 2nd ordered GET request to /off-leave-waits/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    When the 8th ordered request is executed on edge
    And the 9th ordered request is executed on edge
    And the 2nd ordered request is executed
    Then the response payload property outbox.pending is 1 for 6th ordered response on edge
    And the response payload property outbox.pending is 0 for 7th ordered response on edge
    And the 9th ordered response status code is 503 on edge
    And the response payload property error.code is "OFFLINE" for 9th ordered response on edge
    And the response payload properties for 2nd ordered response are:
      | lines[0].sku | backpack |
      | lines[1].sku | bottle   |

  Scenario: What someone did offline is still there when they look as soon as they are back
    When the scene command is run with 'line.mjs back back-looks'
    Then the scene command's output has the following properties:
      | looked | [true]                                             |
      | said   | ["down, something to send", "up, nothing to send"] |

  Scenario: What someone does as soon as they are back comes after what they did offline
    When the scene command is run with 'line.mjs back back-goes-on'
    Then the scene command's output has the following properties:
      | through.status | 200  |
      | through.passed | true |

  @waits
  Scenario: Someone who did much offline is answered while it is being sent over a slow line
    When the scene command is run with 'line.mjs back back-much --late 900 --changes 11'
    Then the scene command's output has the following properties:
      | waitedForAll   | false  |
      | looked         | [true] |
      | through.status | 200    |
