Feature: A register goes on selling when the store cannot reach the origin
  A sale needs something a cut-off store does not have: the payment ledger, which is at the
  origin with the key to the payment provider. The POS takes cash (the cash is in the drawer
  whether or not anything was written down), and the sale has an id made where it is, which
  needs nobody to hand it out: a UUIDv7, or the register's own name for it. When the store is
  back, the origin runs the same sale again under the same id, and its ledger gets the payment
  then. An order that takes the shop's counted numbers (HW-21490) is numbered from a block the
  origin gave the store's machine ahead of time, and a number nobody gave a machine is not
  taken from it.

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

  Scenario: A store's machine is given order numbers to hand out
    Given a PUT request to /_admin/apps/pos-numbers/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/pos-numbers on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}            |
      | app    | pos-numbers                |
      | scopes | ["store-001", "ecommerce"] |
    And the request is executed on edge
    And the appd command is run with 'enrol pos-numbers pos-numbers --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 2nd ordered POST request to /_edge/nodes/pos-numbers/sync on edge
    When the 2nd ordered request is executed on edge
    Then the 2nd ordered response status code is 200 on edge
    And the response payload property numbers['ecommerce/sequence:orders'] is '4000' for 2nd ordered response on edge

  Scenario: Order numbers are given to nobody who does not sign for an enrolled machine
    Given a PUT request to /_admin/apps/pos-nobody/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /pos-nobody/_edge/lease
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | keys | ["ecommerce/sequence:orders"] |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 401
    And the response payload property error.code is "UNSIGNED" for 2nd ordered response

  Scenario: A sale is rung up for cash while the store cannot reach the origin
    Given a PUT request to /_admin/apps/pos-sale/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /pos-sale/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/pos-sale on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}            |
      | app    | pos-sale                   |
      | scopes | ["store-001", "ecommerce"] |
    And the request is executed on edge
    And the appd command is run with 'enrol pos-sale pos-sale --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 2nd ordered GET request to /@pos-sale/pos-sale/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /@pos-sale/pos-sale/store-001/registers/pos-1/open on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered GET request to /@pos-sale/pos-sale/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered GET request to /@pos-sale/pos-sale/store-001/registers/pos-1 on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request on edge
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /_edge/nodes/pos-sale/sync on edge
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /_edge/nodes/pos-sale/link on edge
    And a request payload using an application/json empty content template for 7th ordered request on edge
    And the request payload properties for 7th ordered request on edge are:
      | up | false |
    And the 7th ordered request is executed on edge
    And a 8th ordered POST request to /@pos-sale/pos-sale/store-001/registers/pos-1/sales on edge
    And a request payload using an application/json empty content template for 8th ordered request on edge
    And the request payload properties for 8th ordered request on edge are:
      | lines           | [{"sku": "mug", "quantity": 2}] |
      | tender.type     | cash                            |
      | tender.tendered | 5000                            |
      | reference       | pos-sale-1                      |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 8th ordered request on edge
    And a 9th ordered GET request to /@pos-sale/pos-sale/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 9th ordered request on edge
    And a 3rd ordered GET request to /pos-sale/store-001/inventory/mug
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    When the 8th ordered request is executed on edge
    And the 9th ordered request is executed on edge
    And the 3rd ordered request is executed
    Then the 8th ordered response status code is 201 on edge
    And the response payload properties for 8th ordered response on edge are:
      | order.id            | pos-sale-1           |
      | order.status        | completed            |
      | order.payment.id    | cash-pos-sale-1      |
      | order.totals.total  | 2610                 |
      | change              | 2390                 |
      | register.sales      | 1                    |
      | extras.receipt.path | /receipts/pos-sale-1 |
    And the response header x-appd-offline is '"true"' for 8th ordered response on edge
    And the response header x-appd-pending matches ^[0-9a-f-]{36}$ for 8th ordered response on edge
    And the response payload property onHand is '3' for 9th ordered response on edge
    And the response payload property onHand is '5' for 3rd ordered response

  Scenario: A sale made while cut off is made at the origin under the same number when the store is back
    Given a PUT request to /_admin/apps/pos-back/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /pos-back/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/pos-back on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}            |
      | app    | pos-back                   |
      | scopes | ["store-001", "ecommerce"] |
    And the request is executed on edge
    And the appd command is run with 'enrol pos-back pos-back --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 2nd ordered GET request to /@pos-back/pos-back/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /@pos-back/pos-back/store-001/registers/pos-1/open on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered GET request to /@pos-back/pos-back/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered GET request to /@pos-back/pos-back/store-001/registers/pos-1 on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request on edge
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /_edge/nodes/pos-back/sync on edge
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /_edge/nodes/pos-back/link on edge
    And a request payload using an application/json empty content template for 7th ordered request on edge
    And the request payload properties for 7th ordered request on edge are:
      | up | false |
    And the 7th ordered request is executed on edge
    And a 8th ordered POST request to /@pos-back/pos-back/store-001/registers/pos-1/sales on edge
    And a request payload using an application/json empty content template for 8th ordered request on edge
    And the request payload properties for 8th ordered request on edge are:
      | lines           | [{"sku": "mug", "quantity": 2}] |
      | tender.type     | cash                            |
      | tender.tendered | 5000                            |
      | reference       | pos-back-1                      |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 8th ordered request on edge
    And the 8th ordered request is executed on edge
    And a 9th ordered POST request to /_edge/nodes/pos-back/link on edge
    And a request payload using an application/json empty content template for 9th ordered request on edge
    And the request payload properties for 9th ordered request on edge are:
      | up | true |
    And a 10th ordered GET request to /_edge/nodes/pos-back/outbox on edge
    And a 3rd ordered GET request to /pos-back/store-001/receipts/pos-back-1
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And a 4th ordered GET request to /pos-back/store-001/inventory/mug
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request
    And a 5th ordered GET request to /_admin/apps/pos-back/claims
    When the 9th ordered request is executed on edge
    And the 10th ordered request is executed on edge
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the response payload properties for 10th ordered response on edge are:
      | requests[0].path                    | /registers/pos-1/sales |
      | requests[0].state                   | applied                |
      | requests[0].status                  | 201                    |
      | requests[0].answer.order.id         | pos-back-1             |
      | requests[0].answer.order.payment.id | cash-pos-back-1        |
      | requests[1]                         | undefined              |
    And the 3rd ordered response status code is 200
    And the response payload property onHand is '3' for 4th ordered response
    And the response payload property claims[0] is undefined for 5th ordered response

  Scenario: An order number a store's machine was never given is not taken from it
    Given a PUT request to /_admin/apps/pos-forged/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /pos-forged/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | onHand | 5 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /pos-forged/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload property sku is "mug" for 3rd ordered request
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And the appd command is run with 'enrol pos-forged intruder --key D+w6PPTgyi4Q+zW11goz5/oNYSk6QEQQaUKPZrY7Gng= --scopes store-001,ecommerce'
    And a 4th ordered GET request to /_admin/apps/pos-forged/claims
    When the helper command is run with 'replay pos-forged ecommerce POST /checkout/acct_7f3a9c2e41b8d605 --key acceptance/keys/stranger.json --id 6f1d2c3b-7a48-4e59-9b60-1c2d3e4f5a6b --body @acceptance/payloads/checkout.json --token key-ada-5d0c81f3 --inputs @acceptance/payloads/unleased.json'
    And the 4th ordered request is executed
    Then the helper command's output has the following properties:
      | status | 409     |
      | replay | refused |
    And the response payload properties for 4th ordered response are:
      | claims[0].state  | refused                                             |
      | claims[0].reason | 777 is not a number this node was given to hand out |

  Scenario: What a store sold is not put back on its shelf when the origin refuses the sale
    Given a PUT request to /_admin/apps/pos-stands/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /pos-stands/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /pos-stands/store-001/registers/pos-9/open
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And the 3rd ordered request is executed
    And the appd command is run with 'enrol pos-stands back-room --key D+w6PPTgyi4Q+zW11goz5/oNYSk6QEQQaUKPZrY7Gng= --scopes store-001,ecommerce'
    And a 4th ordered GET request to /pos-stands/store-001/inventory/mug
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request
    When the helper command is run with 'replay pos-stands store-001 POST /registers/pos-9/sales --key acceptance/keys/stranger.json --id 0b7e5a52-1c5d-4f0a-9a43-6d0f6c1b2a90 --body @acceptance/payloads/short.json --token key-maya-70c3e9d2 --inputs @acceptance/payloads/sold-there.json'
    And the 4th ordered request is executed
    Then the helper command's output has the following properties:
      | replay | refused |
    And the response payload property onHand is '5' for 4th ordered response
