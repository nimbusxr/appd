Feature: A store goes on trading when it cannot reach the origin
  A store has a machine of its own. The operator enrols it for the store's scopes, and the
  store's components are embedded in it. While the link to the origin is up it is
  a pipe. When the link is down, the store's handhelds and registers go on talking to it:
  staff sign in, orders are picked and handed over, against the store's copy. When the link
  is back, the origin runs everything again, in order, as the people who did it. What it
  cannot apply, because someone can no longer sign in, it keeps for a person to settle.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |
    And the outage command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |

  Scenario: A store's machine is given nothing until the operator has enrolled it
    Given a PUT request to /_admin/apps/box-stranger/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/box-stranger on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}            |
      | app    | box-stranger               |
      | scopes | ["store-001", "ecommerce"] |
    When the request is executed on edge
    Then the response payload properties for response on edge are:
      | generation    | null                                                                                                |
      | components[0] | undefined                                                                                           |
      | problem       | the origin refused this node its bundle: a node is enrolled by the operator, and signs what it asks |

  Scenario: An enrolled store's machine is given what is embedded in the scopes it was enrolled for
    Given a PUT request to /_admin/apps/box-enrolled/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/box-enrolled on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}            |
      | app    | box-enrolled               |
      | scopes | ["store-001", "ecommerce"] |
    And the request is executed on edge
    And the appd command is run with 'enrol box-enrolled box-enrolled --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 2nd ordered POST request to /_edge/nodes/box-enrolled/sync on edge
    When the 2nd ordered request is executed on edge
    Then the 2nd ordered response status code is 200 on edge
    And the response payload properties for 2nd ordered response on edge are:
      | enrolled       | true                                      |
      | problem        | null                                      |
      | components[11] | ecommerce/orders orders@1.0.0             |
      | components[15] | store-001/accounts accounts@1.0.0         |
      | components[18] | store-001/handheld shell@1.0.0            |
      | components[34] | store-001/store-pickup store-pickup@1.0.0 |
      | components[36] | undefined                                 |

  Scenario: An order is picked and handed over while the store cannot reach the origin
    Given a PUT request to /_admin/apps/box-work/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /box-work/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /box-work/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /box-work/ecommerce/checkout/acct_7f3a9c2e41b8d605
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | box-work-1       |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
      | customer.name  | Ada Lovelace     |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And the 4th ordered request is executed
    And a PUT request to /_edge/nodes/box-work on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}            |
      | app    | box-work                   |
      | scopes | ["store-001", "ecommerce"] |
    And the request is executed on edge
    And the appd command is run with 'enrol box-work box-work --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 2nd ordered GET request to /@box-work/box-work/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@box-work/box-work/store-001/floor on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/box-work/sync on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/box-work/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | false |
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /@box-work/box-work/store-001/pick/box-work-1 on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload property code is '"0490001000077"' for 6th ordered request on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request on edge
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /@box-work/box-work/store-001/fulfillment/box-work-1/ready on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 7th ordered request on edge
    And the 7th ordered request is executed on edge
    And a 8th ordered POST request to /@box-work/box-work/store-001/pickup/confirm on edge
    And a request payload using an application/json empty content template for 8th ordered request on edge
    And the request payload property code is "box-work-1" for 8th ordered request on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 8th ordered request on edge
    And a 9th ordered GET request to /@box-work/box-work/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 9th ordered request on edge
    And a 5th ordered GET request to /box-work/ecommerce/orders/box-work-1
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 5th ordered request
    When the 8th ordered request is executed on edge
    And the 9th ordered request is executed on edge
    And the 5th ordered request is executed
    Then the 8th ordered response status code is 200 on edge
    And the response payload property status is "picked-up" for 8th ordered response on edge
    And the response header x-appd-pending matches ^[0-9a-f-]{36}$ for 8th ordered response on edge
    And the response payload properties for 9th ordered response on edge are:
      | onHand   | 4 |
      | reserved | 0 |
    And the response payload property status is "paid" for 5th ordered response

  Scenario: The pickup feature keeps in the store all that handing an order over takes
    Given a PUT request to /_admin/apps/box-keeps/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /box-keeps/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /box-keeps/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /box-keeps/ecommerce/checkout/acct_7f3a9c2e41b8d605
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | box-keeps-1      |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
      | customer.name  | Ada Lovelace     |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And the 4th ordered request is executed
    And a 5th ordered DELETE request to /_admin/apps/box-keeps/scopes/store-001/components/store-guide
    And the 5th ordered request is executed
    And a PUT request to /_edge/nodes/box-keeps on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}            |
      | app    | box-keeps                  |
      | scopes | ["store-001", "ecommerce"] |
    And the request is executed on edge
    And the appd command is run with 'enrol box-keeps box-keeps --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 2nd ordered GET request to /@box-keeps/box-keeps/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@box-keeps/box-keeps/store-001/pickup/waiting on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request on edge
    And the 3rd ordered request is executed on edge
    And the response payload property waiting[0].setAside is 1 for 3rd ordered response on edge
    And a 4th ordered POST request to /_edge/nodes/box-keeps/sync on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/box-keeps/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | false |
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /@box-keeps/box-keeps/store-001/pick/box-keeps-1 on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload property code is '"0490001000077"' for 6th ordered request on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request on edge
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /@box-keeps/box-keeps/store-001/fulfillment/box-keeps-1/ready on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 7th ordered request on edge
    And the 7th ordered request is executed on edge
    And a 8th ordered POST request to /@box-keeps/box-keeps/store-001/pickup/confirm on edge
    And a request payload using an application/json empty content template for 8th ordered request on edge
    And the request payload property code is "box-keeps-1" for 8th ordered request on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 8th ordered request on edge
    And a 9th ordered GET request to /@box-keeps/box-keeps/store-001/inventory/mug on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 9th ordered request on edge
    And a 6th ordered GET request to /box-keeps/ecommerce/orders/box-keeps-1
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 6th ordered request
    When the 8th ordered request is executed on edge
    And the 9th ordered request is executed on edge
    And the 6th ordered request is executed
    Then the 8th ordered response status code is 200 on edge
    And the response payload property status is "picked-up" for 8th ordered response on edge
    And the response header x-appd-pending matches ^[0-9a-f-]{36}$ for 8th ordered response on edge
    And the response payload properties for 9th ordered response on edge are:
      | onHand   | 4 |
      | reserved | 0 |
    And the response payload property status is "paid" for 6th ordered response

  Scenario: What the store did while cut off is applied at the origin when the link is back
    Given a PUT request to /_admin/apps/box-back/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /box-back/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /box-back/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /box-back/ecommerce/checkout/acct_7f3a9c2e41b8d605
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | box-back-1       |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
      | customer.name  | Ada Lovelace     |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And the 4th ordered request is executed
    And a PUT request to /_edge/nodes/box-back on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}            |
      | app    | box-back                   |
      | scopes | ["store-001", "ecommerce"] |
    And the request is executed on edge
    And the appd command is run with 'enrol box-back box-back --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 2nd ordered GET request to /@box-back/box-back/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@box-back/box-back/store-001/floor on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/box-back/sync on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/box-back/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | false |
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /@box-back/box-back/store-001/pick/box-back-1 on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload property code is '"0490001000077"' for 6th ordered request on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request on edge
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /@box-back/box-back/store-001/fulfillment/box-back-1/ready on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 7th ordered request on edge
    And the 7th ordered request is executed on edge
    And a 8th ordered POST request to /@box-back/box-back/store-001/pickup/confirm on edge
    And a request payload using an application/json empty content template for 8th ordered request on edge
    And the request payload property code is "box-back-1" for 8th ordered request on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 8th ordered request on edge
    And the 8th ordered request is executed on edge
    And a 9th ordered POST request to /_edge/nodes/box-back/link on edge
    And a request payload using an application/json empty content template for 9th ordered request on edge
    And the request payload properties for 9th ordered request on edge are:
      | up | true |
    And a 5th ordered GET request to /box-back/ecommerce/orders/box-back-1
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 5th ordered request
    And a 6th ordered GET request to /box-back/store-001/inventory/mug
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request
    And a 7th ordered GET request to /_admin/apps/box-back/claims
    When the 9th ordered request is executed on edge
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    Then the response payload properties for 9th ordered response on edge are:
      | link           | up |
      | outbox.applied | 3  |
      | outbox.pending | 0  |
      | outbox.held    | 0  |
      | outbox.refused | 0  |
    And the response payload property status is "picked-up" for 5th ordered response
    And the response payload properties for 6th ordered response are:
      | onHand   | 4 |
      | reserved | 0 |
    And the response payload property claims[0] is undefined for 7th ordered response

  Scenario: Someone signs in at the store while it cannot reach the origin
    Given a PUT request to /_admin/apps/box-signin/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /box-signin/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /box-signin/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /box-signin/ecommerce/checkout/acct_7f3a9c2e41b8d605
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | box-signin-1     |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
      | customer.name  | Ada Lovelace     |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And the 4th ordered request is executed
    And a PUT request to /_edge/nodes/box-signin on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}            |
      | app    | box-signin                 |
      | scopes | ["store-001", "ecommerce"] |
    And the request is executed on edge
    And the appd command is run with 'enrol box-signin box-signin --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 2nd ordered GET request to /@box-signin/box-signin/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@box-signin/box-signin/store-001/floor on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/box-signin/sync on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/box-signin/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | false |
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /@box-signin/box-signin/store-001/sessions on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload properties for 6th ordered request on edge are:
      | login    | "1002" |
      | password | "1357" |
    When the 6th ordered request is executed on edge
    Then the 6th ordered response status code is 201 on edge
    And the response payload properties for 6th ordered response on edge are:
      | account.id   | staff_e85a13f0b7c9264d |
      | account.name | Sam Whitlock           |
    And the response payload property token matches ^[0-9a-f]{64}$ for 6th ordered response on edge
    And the response header x-appd-pending matches ^[0-9a-f-]{36}$ for 6th ordered response on edge

  Scenario: A sign-in made while cut off is made again at the origin, and what was typed is not kept
    Given a PUT request to /_admin/apps/box-again/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /box-again/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /box-again/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /box-again/ecommerce/checkout/acct_7f3a9c2e41b8d605
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | box-again-1      |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
      | customer.name  | Ada Lovelace     |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And the 4th ordered request is executed
    And a PUT request to /_edge/nodes/box-again on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}            |
      | app    | box-again                  |
      | scopes | ["store-001", "ecommerce"] |
    And the request is executed on edge
    And the appd command is run with 'enrol box-again box-again --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 2nd ordered GET request to /@box-again/box-again/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@box-again/box-again/store-001/floor on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/box-again/sync on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/box-again/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | false |
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /@box-again/box-again/store-001/sessions on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload properties for 6th ordered request on edge are:
      | login    | "1002" |
      | password | "1357" |
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /_edge/nodes/box-again/link on edge
    And a request payload using an application/json empty content template for 7th ordered request on edge
    And the request payload properties for 7th ordered request on edge are:
      | up | true |
    And a 8th ordered GET request to /_edge/nodes/box-again/outbox on edge
    When the 7th ordered request is executed on edge
    And the 8th ordered request is executed on edge
    Then the response payload properties for 7th ordered response on edge are:
      | outbox.applied | 1 |
      | outbox.held    | 0 |
    And the response payload properties for 8th ordered response on edge are:
      | requests[0].path   | /sessions |
      | requests[0].state  | applied   |
      | requests[0].status | 201       |
      | requests[0].body   | null      |

  Scenario: What someone did while cut off is held when they can no longer sign in
    Given a PUT request to /_admin/apps/box-gone/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /box-gone/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /box-gone/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /box-gone/ecommerce/checkout/acct_7f3a9c2e41b8d605
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | box-gone-1       |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
      | customer.name  | Ada Lovelace     |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And the 4th ordered request is executed
    And a PUT request to /_edge/nodes/box-gone on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}            |
      | app    | box-gone                   |
      | scopes | ["store-001", "ecommerce"] |
    And the request is executed on edge
    And the appd command is run with 'enrol box-gone box-gone --node http://127.0.0.1:8790 --scopes store-001,ecommerce'
    And a 2nd ordered GET request to /@box-gone/box-gone/store-001/account on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@box-gone/box-gone/store-001/floor on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/box-gone/sync on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/box-gone/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | false |
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /@box-gone/box-gone/store-001/pick/box-gone-1 on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload property code is '"0490001000077"' for 6th ordered request on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request on edge
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /@box-gone/box-gone/store-001/fulfillment/box-gone-1/ready on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 7th ordered request on edge
    And the 7th ordered request is executed on edge
    And a 5th ordered PUT request to /_admin/apps/box-gone/scopes/store-001/components/accounts
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | artifact      | accounts@1.0.0                                                                                                                                                                                                |
      | config.kind   | staff                                                                                                                                                                                                         |
      | config.people | [{"id":"staff_e85a13f0b7c9264d","login":"1002","name":"Sam Whitlock","salt":"7f44cf08-e48e-4459-99ac-e801df8943a1","hash":"025caa2f5b463691792257ec9dd1e4c15738b57e69938b25e5df8c0c3839ec7d","rounds":60000}] |
    And the 5th ordered request is executed
    And a 8th ordered POST request to /_edge/nodes/box-gone/link on edge
    And a request payload using an application/json empty content template for 8th ordered request on edge
    And the request payload properties for 8th ordered request on edge are:
      | up | true |
    And a 6th ordered GET request to /_admin/apps/box-gone/claims
    And a 7th ordered GET request to /box-gone/ecommerce/orders/box-gone-1
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 7th ordered request
    When the 8th ordered request is executed on edge
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    Then the response payload properties for 8th ordered response on edge are:
      | outbox.applied | 0 |
      | outbox.held    | 2 |
    And the response payload properties for 6th ordered response are:
      | claims[0].state   | held                                                                       |
      | claims[0].subject | staff_2b90e6a17c4d83f5                                                     |
      | claims[0].scope   | store-001                                                                  |
      | claims[0].path    | /pick/box-gone-1                                                           |
      | claims[0].reason  | made as staff_2b90e6a17c4d83f5 (the node's word), who is not signed in now |
      | claims[1].state   | held                                                                       |
      | claims[1].path    | /fulfillment/box-gone-1/ready                                              |
      | claims[2]         | undefined                                                                  |
    And the response payload property status is "paid" for 7th ordered response

  @isolated
  Scenario: A change the store's machine passed on and heard nothing of is not refused, and happens once
    Given the own-cloud command is run with "box-unanswered"
    And a POST request to /_admin/apps/box-unanswered/scopes/shop/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/box-unanswered on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | box-unanswered  |
      | scopes | ["shop"]        |
    And the request is executed on edge
    And the appd command is run with 'enrol box-unanswered box-unanswered --node http://127.0.0.1:8790 --scopes shop'
    And a 2nd ordered POST request to /_edge/nodes/box-unanswered/sync on edge
    And the 2nd ordered request is executed on edge
    And a 2nd ordered GET request to /box-unanswered/shop/steps
    And the pos command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    When the outage command is run with 'interrupt acceptance/features/examples/omnichannel/offline/interrupt-passed-on.json --to http://127.0.0.1:8790 --once /box-unanswered/shop/steps:first=1'
    And the pos command is run with 'send acceptance/features/examples/omnichannel/offline/interrupt-passed-on.json --to http://127.0.0.1:8790'
    And the 2nd ordered request is executed
    Then the outage command's output has the following properties:
      | killed             | true    |
      | restarted          | true    |
      | interrupted.status | 503     |
      | interrupted.code   | UNKNOWN |
      | interrupted.again  | true    |
    And the pos command's output has the following properties:
      | status | 201 |
    And the response payload properties for 2nd ordered response are:
      | first  | 1 |
      | second | 1 |
