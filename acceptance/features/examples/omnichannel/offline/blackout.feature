Feature: A store goes on selling when it has no power and no connection
  The power goes out at a store: its own machine is gone, and so is its line to the cloud.
  What the staff carry has batteries. The POS on the iPad and the handheld are machines of the
  store, each enrolled by the operator, and each carries the store's components.
  They reach each other directly. So the store goes on selling: cash, and cards,
  which are stored and charged when the cloud can be reached again, as card terminals do. Both
  devices keep one count of the stock. When the power is back, every sale reaches the cloud
  once, under the id it was made with, and every card is charged once.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the provider service with the following properties:
      | url | ${sys:provider.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |

  Scenario: A card is taken on the iPad with nothing to reach, and the handheld counts the sale
    Given a PUT request to /_admin/apps/dark-card/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request payload properties are:
      | scopes.ecommerce.components.payments.config.outside.provider.key | sk_dark_card |
    And the request is executed
    And a 2nd ordered POST request to /dark-card/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/dark-card-ipad on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}                              |
      | app    | dark-card                                    |
      | scopes | ["store-001", "ecommerce"]                   |
      | peers  | ["${sys:edge.url}/_mesh/dark-card-handheld"] |
    And the request is executed on edge
    And a 2nd ordered PUT request to /_edge/nodes/dark-card-handheld on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | origin | ${sys:host.url}                          |
      | app    | dark-card                                |
      | scopes | ["store-001", "ecommerce"]               |
      | peers  | ["${sys:edge.url}/_mesh/dark-card-ipad"] |
    And the 2nd ordered request is executed on edge
    And the appd command is run with 'enrol dark-card dark-card-ipad --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And the appd command is run with 'enrol dark-card dark-card-handheld --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And the store command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the store command is run with 'send acceptance/features/examples/omnichannel/offline/blackout-card.json --to http://127.0.0.1:8790'
    And a 3rd ordered POST request to /_edge/nodes/dark-card-ipad/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/dark-card-handheld/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /@dark-card-ipad/dark-card/store-001/registers/ipad-1/sales on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | lines       | [{"sku": "mug", "quantity": 1}] |
      | tender.type | card                            |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request on edge
    And a 6th ordered POST request to /_edge/nodes/dark-card-ipad/mesh on edge
    And a 7th ordered GET request to /@dark-card-handheld/dark-card/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 7th ordered request on edge
    And a 8th ordered GET request to /_edge/nodes/dark-card-ipad on edge
    When the 5th ordered request is executed on edge
    And the 6th ordered request is executed on edge
    And the 7th ordered request is executed on edge
    And the 8th ordered request is executed on edge
    Then the store command's output has the following properties:
      | register.status | 200 |
      | handheld.status | 200 |
    And the response payload property link is 'down' for 8th ordered response on edge
    And the 5th ordered response status code is 201 on edge
    And the response payload properties for 5th ordered response on edge are:
      | order.payment.method | card      |
      | order.payment.status | stored    |
      | order.status         | completed |
    And the response payload property order.id matches ^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$ for 5th ordered response on edge
    And the response payload property onHand is '4' for 7th ordered response on edge

  Scenario: What was sold in the dark is charged once, and made in the cloud under the same id, when the power is back
    Given a PUT request to /_admin/apps/dark-back/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request payload properties are:
      | scopes.ecommerce.components.payments.config.outside.provider.key | sk_dark_back |
    And the request is executed
    And a 2nd ordered POST request to /dark-back/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/dark-back-ipad on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}                              |
      | app    | dark-back                                    |
      | scopes | ["store-001", "ecommerce"]                   |
      | peers  | ["${sys:edge.url}/_mesh/dark-back-handheld"] |
    And the request is executed on edge
    And a 2nd ordered PUT request to /_edge/nodes/dark-back-handheld on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | origin | ${sys:host.url}                          |
      | app    | dark-back                                |
      | scopes | ["store-001", "ecommerce"]               |
      | peers  | ["${sys:edge.url}/_mesh/dark-back-ipad"] |
    And the 2nd ordered request is executed on edge
    And the appd command is run with 'enrol dark-back dark-back-ipad --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And the appd command is run with 'enrol dark-back dark-back-handheld --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And the store command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the store command is run with 'send acceptance/features/examples/omnichannel/offline/blackout-back.json --to http://127.0.0.1:8790'
    And a 3rd ordered POST request to /_edge/nodes/dark-back-ipad/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/dark-back-handheld/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /@dark-back-ipad/dark-back/store-001/registers/ipad-1/sales on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | lines       | [{"sku": "mug", "quantity": 1}] |
      | tender.type | card                            |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request on edge
    And a 6th ordered POST request to /_edge/nodes/dark-back-ipad/mesh on edge
    And a 7th ordered GET request to /@dark-back-handheld/dark-back/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 7th ordered request on edge
    And the 5th ordered request is executed on edge
    And the 6th ordered request is executed on edge
    And a 8th ordered POST request to /_edge/nodes/dark-back-ipad/link on edge
    And a request payload using an application/json empty content template for 8th ordered request on edge
    And the request payload properties for 8th ordered request on edge are:
      | up | true |
    And a 9th ordered GET request to /_edge/nodes/dark-back-ipad/outbox on edge
    And a GET request to /books/sk_dark_back on provider
    When the 8th ordered request is executed on edge
    And the 9th ordered request is executed on edge
    And the request is executed on provider
    Then the store command's output has the following properties:
      | register.status | 200 |
      | handheld.status | 200 |
    And the response payload properties for 9th ordered response on edge are:
      | requests[0].state                       | applied   |
      | requests[0].status                      | 201       |
      | requests[0].answer.order.payment.method | card      |
      | requests[0].answer.order.payment.status | captured  |
      | requests[1]                             | undefined |
    And the response payload property requests[0].answer.order.id matches ^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$ for 9th ordered response on edge
    And the response payload properties for response on provider are:
      | charges | 1    |
      | times   | 1    |
      | charged | 1305 |
      | kept    | 1305 |

  Scenario: A card payment bigger than the store lets a device take in the dark waits for the power
    Given a PUT request to /_admin/apps/dark-over/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request payload properties are:
      | scopes.ecommerce.components.payments.config.outside.provider.key | sk_dark_over |
    And the request is executed
    And a 2nd ordered POST request to /dark-over/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 12 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/dark-over-ipad on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}                              |
      | app    | dark-over                                    |
      | scopes | ["store-001", "ecommerce"]                   |
      | peers  | ["${sys:edge.url}/_mesh/dark-over-handheld"] |
    And the request is executed on edge
    And a 2nd ordered PUT request to /_edge/nodes/dark-over-handheld on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | origin | ${sys:host.url}                          |
      | app    | dark-over                                |
      | scopes | ["store-001", "ecommerce"]               |
      | peers  | ["${sys:edge.url}/_mesh/dark-over-ipad"] |
    And the 2nd ordered request is executed on edge
    And the appd command is run with 'enrol dark-over dark-over-ipad --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And the appd command is run with 'enrol dark-over dark-over-handheld --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 3rd ordered GET request to /@dark-over-ipad/dark-over/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@dark-over-ipad/dark-over/store-001/registers/ipad-1/open on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered GET request to /@dark-over-ipad/dark-over/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request on edge
    And the 5th ordered request is executed on edge
    And a 6th ordered GET request to /@dark-over-ipad/dark-over/store-001/registers/ipad-1 on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request on edge
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /_edge/nodes/dark-over-ipad/sync on edge
    And the 7th ordered request is executed on edge
    And a 8th ordered GET request to /@dark-over-handheld/dark-over/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 8th ordered request on edge
    And the 8th ordered request is executed on edge
    And a 9th ordered GET request to /@dark-over-handheld/dark-over/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 9th ordered request on edge
    And the 9th ordered request is executed on edge
    And a 10th ordered POST request to /_edge/nodes/dark-over-handheld/sync on edge
    And the 10th ordered request is executed on edge
    And a 11th ordered POST request to /_edge/nodes/dark-over-ipad/link on edge
    And a request payload using an application/json empty content template for 11th ordered request on edge
    And the request payload properties for 11th ordered request on edge are:
      | up | false |
    And the 11th ordered request is executed on edge
    And a 12th ordered POST request to /_edge/nodes/dark-over-handheld/link on edge
    And a request payload using an application/json empty content template for 12th ordered request on edge
    And the request payload properties for 12th ordered request on edge are:
      | up | false |
    And the 12th ordered request is executed on edge
    And a 13th ordered POST request to /@dark-over-ipad/dark-over/store-001/registers/ipad-1/sales on edge
    And a request payload using an application/json empty content template for 13th ordered request on edge
    And the request payload properties for 13th ordered request on edge are:
      | lines       | [{"sku": "mug", "quantity": 10}] |
      | tender.type | card                             |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 13th ordered request on edge
    And a 14th ordered POST request to /_edge/nodes/dark-over-ipad/mesh on edge
    And a 15th ordered GET request to /@dark-over-handheld/dark-over/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 15th ordered request on edge
    When the 13th ordered request is executed on edge
    Then the 13th ordered response status code is 409 on edge
    And the response payload property error.message is 'a card payment of $130.50 has to wait until the store is online: without it, the most is $100.00' for 13th ordered response on edge
