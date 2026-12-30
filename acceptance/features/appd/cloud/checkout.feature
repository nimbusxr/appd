@cloud
Feature: A region is lost while a shopper pays
  A shopper orders one mug with a card, and every machine of the region that their store is at home in
  loses its power at the worst moment. Their phone does as ever: it asks again under the same key until
  it is answered, now by the other region. The card is charged once, for what the order says, and there is
  one order, with one mug set aside for it.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the provider service with the following properties:
      | url | ${sys:provider.url} |
    And the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |
    And the outage command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  Scenario Outline: A region is lost <when> a shopper's card is charged, and there is one order for it
    Given the own-cloud command is run with "<store>"
    And a PUT request to /_admin/apps/<store>/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/<store>/scopes/ecommerce/components/payments
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact                            | payments@1.0.0                    |
      | config.outside.provider.url         | http://provider.localhost:8789/v1 |
      | config.outside.provider.key.$secret | made-up/sk_<store>                |
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /<store>/ecommerce/inventory/online/mug
    And the request header authorization is "Bearer key-maya-70c3e9d2" for 3rd ordered request
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | onHand | 10 |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /<store>/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And the request header authorization is "Bearer key-ada-5d0c81f3" for 4th ordered request
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | sku      | mug |
      | quantity | 1   |
    And the 4th ordered request is executed
    And a 5th ordered GET request to /<store>/ecommerce/orders
    And the request header authorization is "Bearer key-ada-5d0c81f3" for 5th ordered request
    And a 6th ordered GET request to /<store>/ecommerce/inventory/online/mug
    And the request header authorization is "Bearer key-maya-70c3e9d2" for 6th ordered request
    And a GET request to /books/sk_<store> on provider
    And the outage command is run with 'interrupt acceptance/features/appd/cloud/<store>.json --instead "lose east" --once http://127.0.0.1:8789/books/sk_<store>:<sign>'
    When the helper command is run with 'send acceptance/features/appd/cloud/<store>.json'
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    And the request is executed on provider
    Then the outage command's output has the following properties:
      | killed | true |
    And the helper command's output has the following properties:
      | status            | 201  |
      | body.totals.total | 1805 |
    And the response header x-appd-region is "west" for 5th ordered response
    And the response payload properties for 5th ordered response are:
      | orders[0].totals.total | 1805      |
      | orders[1]              | undefined |
    And the response payload properties for 6th ordered response are:
      | reserved | 1 |
    And the response payload properties for response on provider are:
      | times    | 1    |
      | kept     | 1805 |
      | refunded | 0    |

    Examples:
      | when                      | store       | sign        |
      | before                    | card-before | questions=1 |
      | though nobody heard, when | card-after  | times=1     |

  Scenario: A region is lost right after a shopper was told their order is placed, and the order is in the other one, and at home again after it
    Given the own-cloud command is run with "card-done"
    And a PUT request to /_admin/apps/card-done/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/card-done/scopes/ecommerce/components/payments
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact                            | payments@1.0.0                    |
      | config.outside.provider.url         | http://provider.localhost:8789/v1 |
      | config.outside.provider.key.$secret | made-up/sk_card-done              |
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /card-done/ecommerce/inventory/online/mug
    And the request header authorization is "Bearer key-maya-70c3e9d2" for 3rd ordered request
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | onHand | 10 |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /card-done/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And the request header authorization is "Bearer key-ada-5d0c81f3" for 4th ordered request
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | sku      | mug |
      | quantity | 1   |
    And the 4th ordered request is executed
    And a 5th ordered POST request to /card-done/ecommerce/checkout/acct_7f3a9c2e41b8d605
    And the request header authorization is "Bearer key-ada-5d0c81f3" for 5th ordered request
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | fulfillment    | shipping |
      | payment.method | card     |
      | payment.token  | tok_visa |
      | customer.name  | Ada      |
    And the 5th ordered request is executed
    And a 6th ordered GET request to /card-done/ecommerce/orders
    And the request header authorization is "Bearer key-ada-5d0c81f3" for 6th ordered request
    And a 7th ordered GET request to /card-done/ecommerce/orders
    And the request header authorization is "Bearer key-ada-5d0c81f3" for 7th ordered request
    And a 8th ordered GET request to /card-done/ecommerce/inventory/online/mug
    And the request header authorization is "Bearer key-maya-70c3e9d2" for 8th ordered request
    And a GET request to /books/sk_card-done on provider
    When the outage command is run with 'happens card-done "lose east"'
    And the outage command is run with "until /card-done/_health headers.x-appd-region=west --steady 2"
    And the 6th ordered request is executed
    And the outage command is run with 'happens card-done "back east"'
    And the outage command is run with "until /card-done/_health headers.x-appd-region=east --steady 2"
    And the 7th ordered request is executed
    And the 8th ordered request is executed
    And the request is executed on provider
    Then the 5th ordered response status code is 201
    And the response header x-appd-region is "west" for 6th ordered response
    And the response payload properties for 6th ordered response are:
      | orders[0].totals.total | 1805      |
      | orders[1]              | undefined |
    And the response header x-appd-region is "east" for 7th ordered response
    And the response payload properties for 7th ordered response are:
      | orders[0].totals.total | 1805      |
      | orders[1]              | undefined |
    And the response payload properties for 8th ordered response are:
      | reserved | 1 |
    And the response payload properties for response on provider are:
      | times    | 1    |
      | kept     | 1805 |
      | refunded | 0    |
