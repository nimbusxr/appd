Feature: Independent replacement
  One component is replaced by a compatible new version while the application runs. Payments
  2.0.0 talks to a newer provider and offers partial refunds where 1.0.0 could only void.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  Scenario: New requests use the replacement and payments already taken are still there
    Given a PUT request to /_admin/apps/replacement/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /replacement/ecommerce/payments
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | id     | pay-1 |
      | amount | 4200  |
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/replacement/scopes/ecommerce/components/payments
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact | payments@2.0.0 |
    And a 4th ordered GET request to /replacement/ecommerce/payments/pay-1
    And a 5th ordered POST request to /replacement/ecommerce/payments/pay-1/refund
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | amount | 1000 |
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the response header x-served-by is 'payments@1.0.0' for 2nd ordered response
    And the 3rd ordered response status code is 200
    And the response payload property components['ecommerce/payments'] is 'active' for 3rd ordered response
    And the response header x-served-by is 'payments@2.0.0' for 4th ordered response
    And the response payload properties for 4th ordered response are:
      | id        | pay-1    |
      | amount    | 4200     |
      | status    | captured |
      | processor | sim-1    |
      | servedBy  | sim-2    |
    And the 5th ordered response status code is 200
    And the response payload properties for 5th ordered response are:
      | refunded | 1000               |
      | status   | partially-refunded |

  Scenario: Registrations of the replaced version are removed and unrelated components stay available
    Given a PUT request to /_admin/apps/replacement-obsolete/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /replacement-obsolete/ecommerce/payments
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | id     | pay-2 |
      | amount | 900   |
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/replacement-obsolete/scopes/ecommerce/components/payments
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact | payments@2.0.0 |
    And a 4th ordered POST request to /replacement-obsolete/ecommerce/payments/pay-2/void
    And a 5th ordered GET request to /_admin/apps/replacement-obsolete/scopes/ecommerce/components/payments
    And a 6th ordered GET request to /replacement-obsolete/ecommerce/products/mug
    And a 7th ordered GET request to /_admin/apps/replacement-obsolete/scopes/ecommerce/components/online-checkout
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    Then the 4th ordered response status code is 404
    And the response payload property error.code is 'NO_ROUTE' for 4th ordered response
    And the response payload properties for 5th ordered response are:
      | artifact | payments@2.0.0                                                                                                 |
      | status   | active                                                                                                         |
      | routes   | ["ecommerce/route:GET /payments/:","ecommerce/route:POST /payments","ecommerce/route:POST /payments/:/refund"] |
    And the 6th ordered response status code is 200
    And the response header x-served-by is 'catalog@1.0.0' for 6th ordered response
    And the response payload properties for 7th ordered response are:
      | status             | active             |
      | dependsOn.payments | ecommerce/payments |

  Scenario: A request in flight when its component is replaced completes on the version it started on
    Given a PUT request to /_admin/apps/replacement-inflight/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request payload properties are:
      | scopes.ecommerce.components.payments | {"artifact":"payments@1.0.0","config":{"outside":{"provider":{"url":"http://provider.localhost:8789/v1","key":{"$secret":"made-up/sk_replacement_inflight"}}}}} |
    And the request is executed
    And a 2nd ordered GET request to /replacement-inflight/ecommerce/payments/pay-slow
    When the helper command is run with 'overlap acceptance/features/appd/independent-replacement/slow-charge.json acceptance/features/appd/independent-replacement/replace-payments.json --once http://127.0.0.1:8789/books/sk_replacement_inflight:times=1'
    And the 2nd ordered request is executed
    Then the helper command's output has the following properties:
      | first.status         | 201            |
      | first.servedBy       | payments@1.0.0 |
      | first.body.processor | sim-1          |
      | first.body.status    | captured       |
      | second.status        | 200            |
    And the 2nd ordered response status code is 200
    And the response header x-served-by is 'payments@2.0.0' for 2nd ordered response
    And the response payload property amount is 4200 for 2nd ordered response

  Scenario: What a component had registered can be called by requests in flight when it is taken out
    A board looks which notes there are, and asks whoever pinned one what it says. If they leave in
    between, that request still hears it. The next one does not find the note.
    Given a PUT request to /_admin/apps/replacement-pinned/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact     | noticeboard@1.0.0                                              |
      | scopes.main.components.weather.artifact   | pinner@1.0.0                                                   |
      | scopes.main.components.weather.config.pin | [{"operation":"note","id":"forecast","data":{},"says":"rain"}] |
    And the request is executed
    And a 2nd ordered GET request to /replacement-pinned/main/board/news?after=10
    When the helper command is run with 'overlap acceptance/features/appd/independent-replacement/slow-board.json acceptance/features/appd/independent-replacement/take-out-weather.json --after 1500'
    And the 2nd ordered request is executed
    Then the helper command's output has the following properties:
      | first.status     | 200                               |
      | first.body.said  | [{"id":"forecast","says":"rain"}] |
      | first.body.notes | []                                |
      | second.status    | 200                               |
    And the response payload properties for 2nd ordered response are:
      | said | [] |
