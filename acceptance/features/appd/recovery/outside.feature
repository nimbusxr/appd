Feature: What is done outside is done once, or undone
  A card that is charged is charged in a system this application does not run, and no copy of
  ours can take that back. A component has no network: it asks the host to ask, and the host
  asks under a name that follows from the change itself. If the answer is lost, or whatever
  asked dies, the same question is asked again under the same name, and is done once. And a
  component says how to undo what it did: if the change comes to nothing after all, wherever
  it failed, the host sees to it that everything it did is undone.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the provider service with the following properties:
      | url | ${sys:provider.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the outage command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |

  Scenario: A card is charged once though the provider's answer was lost
    Given a POST request to /_admin/apps/outside-lost/scopes/shop/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                            | payments@1.0.0                    |
      | config.outside.provider.url         | http://provider.localhost:8789/v1 |
      | config.outside.provider.key.$secret | made-up/sk_outside_lost           |
    And the request is executed
    And a 2nd ordered POST request to /outside-lost/shop/payments
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | id      | pay-outside-lost |
      | orderId | outside-lost-1   |
      | amount  | 1800             |
      | token   | tok_lost         |
    And a GET request to /books/sk_outside_lost on provider
    When the 2nd ordered request is executed
    And the request is executed on provider
    Then the 2nd ordered response status code is 201
    And the response payload properties for 2nd ordered response are:
      | id     | pay-outside-lost |
      | status | captured         |
    And the response payload properties for response on provider are:
      | questions | 2    |
      | times     | 1    |
      | charged   | 1800 |

  Scenario: A component that only looks goes on when nobody answers, and nobody asks again later
    Given a POST request to /_admin/apps/outside-look/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                | lookout@1.0.0      |
      | config.outside.away.url | http://127.0.0.1:9 |
    And the request is executed
    And a 2nd ordered POST request to /outside-look/main/ask
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | away  |
      | path   | /look |
      | looks  | true  |
      | body   | {}    |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | heard | nobody |

  Scenario: A card the provider declines is not charged, and whoever asked is told why
    Given a POST request to /_admin/apps/outside-declined/scopes/shop/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                            | payments@1.0.0                    |
      | config.outside.provider.url         | http://provider.localhost:8789/v1 |
      | config.outside.provider.key.$secret | made-up/sk_outside_declined       |
    And the request is executed
    And a 2nd ordered POST request to /outside-declined/shop/payments
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | id      | pay-outside-declined |
      | orderId | outside-declined-1   |
      | amount  | 1800                 |
      | token   | tok_decline          |
    And a 3rd ordered GET request to /outside-declined/shop/payments/pay-outside-declined
    And a GET request to /books/sk_outside_declined on provider
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the request is executed on provider
    Then the 2nd ordered response status code is 402
    And the response payload property error.message is "Your card was declined." for 2nd ordered response
    And the 3rd ordered response status code is 404
    And the response payload properties for response on provider are:
      | questions | 1 |
      | charged   | 0 |

  @isolated
  Scenario: A card is charged once though the host died while the provider was answering
    Given the own-cloud command is run with "outside-died"
    And a POST request to /_admin/apps/outside-died/scopes/shop/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                            | payments@1.0.0                    |
      | config.outside.provider.url         | http://provider.localhost:8789/v1 |
      | config.outside.provider.key.$secret | made-up/sk_outside_died           |
    And the request is executed
    And the outage command is run with 'interrupt acceptance/features/appd/recovery/interrupt-charge.json --once http://127.0.0.1:8789/books/sk_outside_died:times=1'
    And a GET request to /books/sk_outside_died on provider
    When the helper command is run with 'send acceptance/features/appd/recovery/interrupt-charge.json'
    And the request is executed on provider
    Then the helper command's output has the following properties:
      | status      | 201              |
      | body.id     | pay-outside-died |
      | body.status | captured         |
    And the outage command's output has the following properties:
      | killed    | true |
      | restarted | true |
    And the response payload properties for response on provider are:
      | times   | 1    |
      | charged | 2400 |

  @isolated
  Scenario: A change that nobody gave a key is finished too when the host died half way
    Given the own-cloud command is run with "outside-left"
    And a POST request to /_admin/apps/outside-left/scopes/shop/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                            | payments@1.0.0                    |
      | config.outside.provider.url         | http://provider.localhost:8789/v1 |
      | config.outside.provider.key.$secret | made-up/sk_outside_left           |
    And the request is executed
    And a GET request to /books/sk_outside_left on provider
    When the outage command is run with 'interrupt acceptance/features/appd/recovery/interrupt-charge-no-key.json --once http://127.0.0.1:8789/books/sk_outside_left:times=1'
    And the helper command is run with 'until /outside-left/shop/payments/pay-outside-left status=captured --within 60'
    And the request is executed on provider
    Then the helper command's output has the following properties:
      | id     | pay-outside-left |
      | status | captured         |
    And the outage command's output has the following properties:
      | killed    | true |
      | restarted | true |
    And the response payload properties for response on provider are:
      | times   | 1    |
      | charged | 3100 |

  Scenario: An order that is refused after its card was charged costs nothing and keeps nothing
    Given a PUT request to /_admin/apps/outside-refused/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/outside-refused/scopes/ecommerce/components/payments
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact                            | payments@1.0.0                    |
      | config.outside.provider.url         | http://provider.localhost:8789/v1 |
      | config.outside.provider.key.$secret | made-up/sk_outside_refused        |
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /outside-refused/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | onHand | 10 |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /outside-refused/ecommerce/carts/first/items
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | sku      | mug |
      | quantity | 1   |
    And the 4th ordered request is executed
    And a 5th ordered POST request to /outside-refused/ecommerce/checkout/first
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | fulfillment    | shipping          |
      | reference      | outside-refused-1 |
      | payment.method | card              |
      | payment.token  | tok_visa          |
    And the 5th ordered request is executed
    And a 6th ordered POST request to /outside-refused/ecommerce/shipments/outside-refused-1/ship
    And the 6th ordered request is executed
    And a 7th ordered POST request to /outside-refused/ecommerce/carts/second/items
    And a request payload using an application/json empty content template for 7th ordered request
    And the request payload properties for 7th ordered request are:
      | sku      | mug |
      | quantity | 3   |
    And the 7th ordered request is executed
    And a 8th ordered POST request to /outside-refused/ecommerce/checkout/second
    And a request payload using an application/json empty content template for 8th ordered request
    And the request payload properties for 8th ordered request are:
      | fulfillment    | shipping          |
      | reference      | outside-refused-1 |
      | payment.method | card              |
      | payment.token  | tok_visa          |
    And a 9th ordered GET request to /outside-refused/ecommerce/inventory/online/mug
    And a GET request to /books/sk_outside_refused on provider
    When the 8th ordered request is executed
    And the 9th ordered request is executed
    And the request is executed on provider
    Then the 5th ordered response status code is 201
    And the 8th ordered response status code is 409
    And the response payload property error.message is "order outside-refused-1 already exists" for 8th ordered response
    And the response payload properties for 9th ordered response are:
      | onHand    | 9 |
      | available | 9 |
    And the response payload properties for response on provider are:
      | charges  | 2    |
      | charged  | 5800 |
      | refunded | 4100 |
      | kept     | 1700 |

  @isolated
  Scenario: An order whose host died after its card was charged, and which is refused then, costs nothing and keeps nothing
    Given the own-cloud command is run with "outside-dead"
    And a PUT request to /_admin/apps/outside-dead/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/outside-dead/scopes/ecommerce/components/payments
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact                            | payments@1.0.0                    |
      | config.outside.provider.url         | http://provider.localhost:8789/v1 |
      | config.outside.provider.key.$secret | made-up/sk_outside_dead           |
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /outside-dead/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | onHand | 10 |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /outside-dead/ecommerce/carts/first/items
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | sku      | mug |
      | quantity | 1   |
    And the 4th ordered request is executed
    And a 5th ordered POST request to /outside-dead/ecommerce/checkout/first
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | fulfillment    | shipping       |
      | reference      | outside-dead-1 |
      | payment.method | card           |
      | payment.token  | tok_visa       |
    And the 5th ordered request is executed
    And a 6th ordered POST request to /outside-dead/ecommerce/shipments/outside-dead-1/ship
    And the 6th ordered request is executed
    And a 7th ordered POST request to /outside-dead/ecommerce/carts/second/items
    And a request payload using an application/json empty content template for 7th ordered request
    And the request payload properties for 7th ordered request are:
      | sku      | mug |
      | quantity | 3   |
    And the 7th ordered request is executed
    And the outage command is run with 'interrupt acceptance/features/appd/recovery/interrupt-order.json --once http://127.0.0.1:8789/books/sk_outside_dead:times=2'
    And a 8th ordered GET request to /outside-dead/ecommerce/inventory/online/mug
    And a 9th ordered GET request to /_admin/apps/outside-dead/claims
    And a GET request to /books/sk_outside_dead on provider
    When the helper command is run with 'send acceptance/features/appd/recovery/interrupt-order.json'
    And the 8th ordered request is executed
    And the 9th ordered request is executed
    And the request is executed on provider
    Then the helper command's output has the following properties:
      | status | 409 |
    And the outage command's output has the following properties:
      | killed    | true |
      | restarted | true |
    And the response payload properties for 8th ordered response are:
      | onHand    | 9 |
      | available | 9 |
    And the response payload property claims[0] is undefined for 9th ordered response
    And the response payload properties for response on provider are:
      | times    | 2    |
      | charged  | 5800 |
      | refunded | 4100 |

  @waits
  Scenario: What cannot be undone right away is tried again until it is
    Given a PUT request to /_admin/apps/outside-stuck/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/outside-stuck/scopes/ecommerce/components/payments
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact                            | payments@1.0.0                    |
      | config.outside.provider.url         | http://provider.localhost:8789/v1 |
      | config.outside.provider.key.$secret | made-up/sk_outside_stuck          |
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /outside-stuck/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | onHand | 10 |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /outside-stuck/ecommerce/carts/first/items
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | sku      | mug |
      | quantity | 1   |
    And the 4th ordered request is executed
    And a 5th ordered POST request to /outside-stuck/ecommerce/checkout/first
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | fulfillment    | shipping        |
      | reference      | outside-stuck-1 |
      | payment.method | card            |
      | payment.token  | tok_visa        |
    And the 5th ordered request is executed
    And a 6th ordered POST request to /outside-stuck/ecommerce/shipments/outside-stuck-1/ship
    And the 6th ordered request is executed
    And a 7th ordered POST request to /outside-stuck/ecommerce/carts/second/items
    And a request payload using an application/json empty content template for 7th ordered request
    And the request payload properties for 7th ordered request are:
      | sku      | mug |
      | quantity | 3   |
    And the 7th ordered request is executed
    And a 8th ordered POST request to /outside-stuck/ecommerce/checkout/second
    And a request payload using an application/json empty content template for 8th ordered request
    And the request payload properties for 8th ordered request are:
      | fulfillment    | shipping        |
      | reference      | outside-stuck-1 |
      | payment.method | card            |
      | payment.token  | tok_stuck       |
    When the 8th ordered request is executed
    And the helper command is run with 'until http://127.0.0.1:8789/books/sk_outside_stuck refunded=4100 --within 60'
    Then the 8th ordered response status code is 409
    And the helper command's output has the following properties:
      | charges  | 2    |
      | refunded | 4100 |
      | kept     | 1700 |
