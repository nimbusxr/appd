Feature: A change happens once
  Whoever sent a change and heard nothing back does not know whether it was done. So each
  change has a key its sender gave it, and is sent again under the same key until it is
  answered: it happens once. A change that was begun is finished, even if whatever ran it
  died half way and nobody asks again.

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
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 1m                    |
    And the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |

  Scenario: A change that is sent again with its key is answered as it was the first time
    Given a POST request to /_admin/apps/once-twice/scopes/shop/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /once-twice/shop/steps
    And the request header idempotency-key is "once-twice-1" for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | ms | 0 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /once-twice/shop/steps
    And the request header idempotency-key is "once-twice-1" for 3rd ordered request
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | ms | 0 |
    And a 4th ordered GET request to /once-twice/shop/steps
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 3rd ordered response status code is 201
    And the response header idempotency-replayed is '"true"' for 3rd ordered response
    And the response payload properties for 3rd ordered response are:
      | first  | 1 |
      | second | 1 |
    And the response payload properties for 4th ordered response are:
      | first  | 1 |
      | second | 1 |

  Scenario: A key that was used for one change is refused for another
    Given a POST request to /_admin/apps/once-other/scopes/shop/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /once-other/shop/steps
    And the request header idempotency-key is "once-other-1" for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | ms | 0 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /once-other/shop/steps
    And the request header idempotency-key is "once-other-1" for 3rd ordered request
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | ms | 1 |
    And a 4th ordered GET request to /once-other/shop/steps
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 3rd ordered response status code is 422
    And the response payload property error.code is "KEY_USED" for 3rd ordered response
    And the response payload property first is 1 for 4th ordered response

  Scenario: The same key from someone else is another change
    Given a POST request to /_admin/apps/once-whose/scopes/shop/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /once-whose/shop/steps
    And the request headers for 2nd ordered request are:
      | header          | value        |
      | idempotency-key | once-whose-1 |
      | authorization   | Bearer one   |
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | ms | 0 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /once-whose/shop/steps
    And the request headers for 3rd ordered request are:
      | header          | value          |
      | idempotency-key | once-whose-1   |
      | authorization   | Bearer another |
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | ms | 0 |
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 201
    And the response header idempotency-replayed is missing for 3rd ordered response
    And the response payload property first is 2 for 3rd ordered response

  @waits
  Scenario: Whoever waits long for a change hears what came of it, though a second run of it ended first
    Given a POST request to /_admin/apps/once-long/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                            | lookout@1.0.0                     |
      | config.outside.provider.url         | http://provider.localhost:8789/v1 |
      | config.outside.provider.key.$secret | made-up/sk_once_long              |
    And the request is executed
    And a 2nd ordered POST request to /once-long/main/ask
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system              | provider         |
      | path                | /payment_intents |
      | before              | 3000             |
      | times               | 7                |
      | body.amount         | 700              |
      | body.payment_method | tok_first        |
    And a GET request to /books/sk_once_long on provider
    When the 2nd ordered request is executed
    And the request is executed on provider
    Then the 2nd ordered response status code is 201
    And the response payload properties for 2nd ordered response are:
      | amount | 700       |
      | status | succeeded |
    And the response payload properties for response on provider are:
      | questions | 14   |
      | times     | 7    |
      | charged   | 4900 |

  Scenario: A system outside that takes its time is not asked the same again meanwhile
    Given a POST request to /_admin/apps/once-slow/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                            | lookout@1.0.0                     |
      | config.outside.provider.url         | http://provider.localhost:8789/v1 |
      | config.outside.provider.key.$secret | made-up/sk_once_slow              |
    And the request is executed
    And a 2nd ordered POST request to /once-slow/main/ask
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system              | provider         |
      | path                | /payment_intents |
      | times               | 7                |
      | body.amount         | 300              |
      | body.payment_method | tok_slow         |
    And a GET request to /books/sk_once_slow on provider
    When the 2nd ordered request is executed
    And the request is executed on provider
    Then the 2nd ordered response status code is 201
    And the response payload properties for response on provider are:
      | questions | 7    |
      | times     | 7    |
      | charged   | 2100 |

  @isolated
  Scenario: A change whose host died half way is gone on with when it is sent again
    Given the own-cloud command is run with "once-again"
    And a POST request to /_admin/apps/once-again/scopes/shop/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
    And the request is executed
    And the outage command is run with 'interrupt acceptance/features/appd/recovery/interrupt-asked-again.json --once /once-again/shop/steps:first=1'
    And a 2nd ordered GET request to /once-again/shop/steps
    When the helper command is run with 'send acceptance/features/appd/recovery/interrupt-asked-again.json'
    And the 2nd ordered request is executed
    Then the helper command's output has the following properties:
      | status | 201 |
    And the outage command's output has the following properties:
      | killed    | true |
      | restarted | true |
    And the response payload properties for 2nd ordered response are:
      | first  | 1 |
      | second | 1 |

  @isolated
  Scenario: A change whose host died half way is finished though nobody asks again
    Given the own-cloud command is run with "once-left"
    And a POST request to /_admin/apps/once-left/scopes/shop/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
    And the request is executed
    When the outage command is run with 'interrupt acceptance/features/appd/recovery/interrupt-two-steps.json --once /once-left/shop/steps:first=1'
    And the helper command is run with 'until /once-left/shop/steps second=1 --within 60'
    Then the helper command's output has the following properties:
      | first  | 1 |
      | second | 1 |
    And the outage command's output has the following properties:
      | killed    | true |
      | restarted | true |

  @isolated
  Scenario: A change whose host died once it had made its record is not refused for that, though the configuration is another by then
    Given the own-cloud command is run with "once-ticket"
    And a POST request to /_admin/apps/once-ticket/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact    | tickets@1.0.0 |
      | config.says | come in       |
    And the request is executed
    And the outage command is run with 'interrupt acceptance/features/appd/recovery/interrupt-ticket.json --once /once-ticket/main/tickets/T-1:id=T-1'
    And the helper command is run with 'until /once-ticket/main/board last=T-1 --within 30'
    And the appd command is run with 'replace once-ticket main tickets 1.0.0 --config {"says":"wait"}'
    And a 2nd ordered GET request to /once-ticket/main/tickets/T-1
    And a 3rd ordered GET request to /once-ticket/main/tickets/T-2
    When the helper command is run with 'send acceptance/features/appd/recovery/interrupt-ticket.json'
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the helper command's output has the following properties:
      | status    | 201     |
      | body.id   | T-1     |
      | body.says | come in |
    And the outage command's output has the following properties:
      | killed    | true |
      | restarted | true |
    And the response payload property says is "come in" for 2nd ordered response
    And the 3rd ordered response status code is 404

  @isolated
  Scenario: A change that another version refuses for what it had done itself is a person's to look at, and nothing of it is undone before they say so
    Given the own-cloud command is run with "once-replaced"
    And a POST request to /_admin/apps/once-replaced/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact    | tickets@1.0.0 |
      | config.says | come in       |
    And the request is executed
    And the outage command is run with 'interrupt acceptance/features/appd/recovery/interrupt-replaced.json --once /once-replaced/main/tickets/T-1:id=T-1'
    And the helper command is run with 'until /once-replaced/main/board last=T-1 --within 30'
    And the appd command is run with 'replace once-replaced main tickets 2.0.0 --config {"says":"wait"}'
    And a 2nd ordered GET request to /_admin/apps/once-replaced/claims
    And a 3rd ordered GET request to /once-replaced/main/tickets/T-1
    And a 4th ordered GET request to /once-replaced/main/board
    When the helper command is run with 'send acceptance/features/appd/recovery/interrupt-replaced.json'
    And the appd command is run with 'settle once-replaced once:2b439d68dd79b12beffcd9e329a04ff29bfbd0eb'
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the helper command's output has the following properties:
      | status             | 409                                                                   |
      | body.error.code    | HALF_DONE                                                             |
      | body.error.message | this was begun, and how far it got is not known: a person has to look |
    And the outage command's output has the following properties:
      | killed    | true |
      | restarted | true |
    And the response payload properties for 2nd ordered response are:
      | claims[0].path                 | /tickets     |
      | claims[0].state                | refused      |
      | claims[0].status               | 409          |
      | claims[0].undoes[0].component  | main/tickets |
      | claims[0].undoes[0].entrypoint | Wipe         |
      | claims[1]                      | undefined    |
    And the appd command's exit code is 1
    And the appd command's error output contains 'main/tickets (Wipe) would undo what this did, and nobody knows how much that was. Look, and say which'
    And the response payload property says is "come in" for 3rd ordered response
    And the response payload property last is "T-1" for 4th ordered response

  @isolated
  Scenario: Whoever sees that all of it was done says that it stands, and nothing of it is undone
    Given the own-cloud command is run with "once-stands"
    And a POST request to /_admin/apps/once-stands/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact    | tickets@1.0.0 |
      | config.says | come in       |
    And the request is executed
    And the outage command is run with 'interrupt acceptance/features/appd/recovery/interrupt-stands.json --once /once-stands/main/tickets/T-1:id=T-1'
    And the helper command is run with 'until /once-stands/main/board last=T-1 --within 30'
    And the appd command is run with 'replace once-stands main tickets 2.0.0 --config {"says":"wait"}'
    And the helper command is run with 'send acceptance/features/appd/recovery/interrupt-stands.json'
    And a 2nd ordered GET request to /_admin/apps/once-stands/claims
    And a 3rd ordered GET request to /once-stands/main/tickets/T-1
    And a 4th ordered GET request to /once-stands/main/board
    When the appd command is run with 'settle once-stands once:399ba809fc95f8d2afdeadb122b749cef5a042cc --stands --by maya'
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the appd command's output has the following properties:
      | settledBy | maya |
    And the response payload property claims[0] is undefined for 2nd ordered response
    And the response payload property says is "come in" for 3rd ordered response
    And the response payload property last is "T-1" for 4th ordered response

  @isolated
  Scenario: Whoever sees that only a part of it was done says that it is to be undone, and it is
    Given the own-cloud command is run with "once-undo"
    And a POST request to /_admin/apps/once-undo/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact    | tickets@1.0.0 |
      | config.says | come in       |
    And the request is executed
    And the outage command is run with 'interrupt acceptance/features/appd/recovery/interrupt-undo.json --once /once-undo/main/tickets/T-1:id=T-1'
    And the helper command is run with 'until /once-undo/main/board last=T-1 --within 30'
    And the appd command is run with 'replace once-undo main tickets 2.0.0 --config {"says":"wait"}'
    And the helper command is run with 'send acceptance/features/appd/recovery/interrupt-undo.json'
    And a 2nd ordered GET request to /_admin/apps/once-undo/claims
    When the appd command is run with 'settle once-undo once:c34b96b5c01924bf457ed94cf773a45dfd091f41 --undo --by maya'
    And the 2nd ordered request is executed
    And the helper command is run with 'until /once-undo/main/board last=null --within 20'
    Then the appd command's output has the following properties:
      | settledBy | maya |
    And the response payload property claims[0] is undefined for 2nd ordered response
    And the helper command's exit code is 0

  @isolated
  Scenario: A change whose host died half way is given up if it breaks down each time, and a person hears of it
    Given the own-cloud command is run with "once-broken"
    And a POST request to /_admin/apps/once-broken/scopes/shop/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
    And the request is executed
    And the outage command is run with 'interrupt acceptance/features/appd/recovery/interrupt-broken.json --once /once-broken/shop/steps:first=1'
    And a 2nd ordered GET request to /_admin/apps/once-broken/claims
    When the helper command is run with 'send acceptance/features/appd/recovery/interrupt-broken.json'
    And the 2nd ordered request is executed
    Then the helper command's output has the following properties:
      | status | 502 |
    And the outage command's output has the following properties:
      | killed    | true |
      | restarted | true |
    And the response payload properties for 2nd ordered response are:
      | claims[0].path   | /steps    |
      | claims[0].state  | failed    |
      | claims[0].status | 502       |
      | claims[1]        | undefined |
