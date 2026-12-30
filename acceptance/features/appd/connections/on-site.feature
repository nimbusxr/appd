@building
Feature: A server in a building asks by itself what only it reaches, and what it was given a key for
  A printer in a building is reached from there and from nowhere else, and somebody at a counter pays a fee whether the
  building's line works or not. So a server that the operator enrolled asks such systems by itself: those that the operator
  named when they enrolled it, where the operator said on that server that they are, and with keys that were set there. The
  composition says none of this, and the cloud sends no server a key.

  With a connection the cloud decides, and has the server ask what only the server reaches. Without one the server decides, and
  what it was told goes to the cloud with the change: so both come to the same, and nobody is asked a second time. Where
  nobody knows whether something was done, it is not done once more, unless the composition says that this does no harm.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the provider service with the following properties:
      | url | ${sys:provider.url} |
    # The printer (models/mappings/printer.json): it prints what it is sent.
    And the mocked printer service with the following properties:
      | url | ${sys:models.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |
    And the outage command with the following properties:
      | command | mise exec -- node acceptance/scenes/building.mjs |
      | dir     | ..                                               |
      | timeout | 3m                                               |

  Scenario: A server that is cut off prints at the printer that only it reaches, and takes a payment with the key that was set on it
    Given the building service with the following properties:
      | url | http://127.0.0.1:8761 |
    And a POST request to /_admin/apps/calls-cut/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                            | roaming-lookout@1.0.0             |
      | config.outside.printer              | {}                                |
      | config.outside.payments.url         | http://provider.localhost:8789/v1 |
      | config.outside.payments.key.$secret | made-up/set-at-the-cloud-payments |
      | config.outside.payments.idempotent  | true                              |
    And the request is executed
    And the appd command is run with 'enrol calls-cut default --node http://127.0.0.1:8761 --scopes main --asks printer,payments'
    And a POST request to /_edge/nodes/default/sync on building
    And the request is executed on building
    And a 2nd ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 2nd ordered request on building
    And the request payload properties for 2nd ordered request on building are:
      | up | false |
    And the 2nd ordered request is executed on building
    And a 3rd ordered POST request to /calls-cut/main/ask on building
    And a request payload using an application/json empty content template for 3rd ordered request on building
    And the request payload properties for 3rd ordered request on building are:
      | system    | printer                |
      | path      | /calls-cut/slips       |
      | body.text | Emma, back on the 14th |
    And a 4th ordered POST request to /calls-cut/main/ask on building
    And a request payload using an application/json empty content template for 4th ordered request on building
    And the request payload properties for 4th ordered request on building are:
      | system                  | payments         |
      | path                    | /payment_intents |
      | body.amount             | 450              |
      | body.payment_method     | tok_visa         |
      | body.metadata.reference | calls-cut        |
    And a GET request to /books/set-on-the-server-payments on provider
    And a 2nd ordered GET request to /books/set-at-the-cloud-payments on provider
    When the 3rd ordered request is executed on building
    And the 4th ordered request is executed on building
    And the request is executed on provider
    And the 2nd ordered request is executed on provider
    Then the 3rd ordered response status code is 201 on building
    And the response payload property printed is "Emma, back on the 14th" for 3rd ordered response on building
    And the mocked POST request to path /printer/calls-cut/slips named slip was received by printer
    And the mocked request named slip on printer was received exactly 1 time
    And the 4th ordered response status code is 201 on building
    And the response payload properties for response on provider are:
      | charges | 1   |
      | charged | 450 |
    And the response payload property questions is 0 for 2nd ordered response on provider

  Scenario: When the line is back the cloud comes to the same, and nothing is printed or charged a second time
    Given the building service with the following properties:
      | url | http://127.0.0.1:8762 |
    And a POST request to /_admin/apps/calls-back/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                         | roaming-lookout@1.0.0             |
      | config.outside.printer           | {}                                |
      | config.outside.fines.url         | http://provider.localhost:8789/v1 |
      | config.outside.fines.key.$secret | made-up/set-at-the-cloud-fines    |
      | config.outside.fines.idempotent  | true                              |
    And the request is executed
    And the appd command is run with 'enrol calls-back default --node http://127.0.0.1:8762 --scopes main --asks printer,fines'
    And a POST request to /_edge/nodes/default/sync on building
    And the request is executed on building
    And a 2nd ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 2nd ordered request on building
    And the request payload properties for 2nd ordered request on building are:
      | up | false |
    And the 2nd ordered request is executed on building
    And a 3rd ordered POST request to /calls-back/main/notes/slip on building
    And a request payload using an application/json empty content template for 3rd ordered request on building
    And the request payload properties for 3rd ordered request on building are:
      | system    | printer             |
      | path      | /calls-back/slips   |
      | body.text | Emma, two days late |
    And the 3rd ordered request is executed on building
    And a 4th ordered POST request to /calls-back/main/notes/fine on building
    And a request payload using an application/json empty content template for 4th ordered request on building
    And the request payload properties for 4th ordered request on building are:
      | system                  | fines            |
      | path                    | /payment_intents |
      | body.amount             | 80               |
      | body.payment_method     | tok_visa         |
      | body.metadata.reference | calls-back       |
    And the 4th ordered request is executed on building
    And a 5th ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 5th ordered request on building
    And the request payload properties for 5th ordered request on building are:
      | up | true |
    And a 2nd ordered GET request to /calls-back/main/notes/slip
    And a 3rd ordered GET request to /_admin/apps/calls-back/claims
    And a GET request to /books/set-on-the-server-fines on provider
    And a 2nd ordered GET request to /books/set-at-the-cloud-fines on provider
    When the 5th ordered request is executed on building
    And the helper command is run with 'until /calls-back/main/notes/fine heard.status=succeeded --each http://127.0.0.1:8762/_edge/nodes/default/sync --within 60'
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the request is executed on provider
    And the 2nd ordered request is executed on provider
    Then the helper command's output has the following properties:
      | heard.amount             | 80         |
      | heard.metadata.reference | calls-back |
    And the response payload property heard.printed is "Emma, two days late" for 2nd ordered response
    And the response payload property claims[0] is undefined for 3rd ordered response
    And the mocked POST request to path /printer/calls-back/slips named slip was received by printer
    And the mocked request named slip on printer was received exactly 1 time
    And the response payload properties for response on provider are:
      | questions | 1  |
      | charged   | 80 |
    And the response payload property questions is 0 for 2nd ordered response on provider

  Scenario: A server that dies while the printer has its question does not ask again, and says that nobody knows
    Given a POST request to /_admin/apps/calls-dies/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact               | roaming-lookout@1.0.0 |
      | config.outside.printer | {}                    |
    And the request is executed
    When the outage command is run with 'asked calls-dies acceptance/features/appd/connections/asked-printer.json --outside acceptance/keys/building.json --once ${sys:models.url}/printer/slow:asked=1'
    Then the outage command's output has the following properties:
      | first                | nobody answered                                                                      |
      | status               | 504                                                                                  |
      | answer.error.message | unknown: "printer" was asked and did not answer, so nobody knows whether it was done |
      | seen                 | 1                                                                                    |

  Scenario: A server that dies while it takes a payment asks again under the same name, and it is taken once
    Given a POST request to /_admin/apps/calls-dies-once/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                            | roaming-lookout@1.0.0             |
      | config.outside.deposits.url         | http://provider.localhost:8789/v1 |
      | config.outside.deposits.key.$secret | made-up/set-at-the-cloud-deposits |
      | config.outside.deposits.idempotent  | true                              |
    And the request is executed
    And a GET request to /books/set-on-the-server-deposits on provider
    When the outage command is run with 'asked calls-dies-once acceptance/features/appd/connections/asked-deposit.json --outside acceptance/keys/building.json --once ${sys:provider.url}/books/set-on-the-server-deposits:questions=1'
    And the request is executed on provider
    Then the outage command's output has the following properties:
      | first         | nobody answered |
      | status        | 201             |
      | answer.amount | 2000            |
    And the response payload properties for response on provider are:
      | questions | 2    |
      | times     | 1    |
      | charged   | 2000 |

  Scenario: Whoever has something printed hears at once that nobody knows, where the printer does not answer
    Given the building service with the following properties:
      | url | http://127.0.0.1:8763 |
    And a POST request to /_admin/apps/calls-unanswered/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact               | roaming-lookout@1.0.0 |
      | config.outside.printer | {}                    |
    And the request is executed
    And the appd command is run with 'enrol calls-unanswered default --node http://127.0.0.1:8763 --scopes main --asks printer'
    And a POST request to /_edge/nodes/default/sync on building
    And the request is executed on building
    And a 2nd ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 2nd ordered request on building
    And the request payload properties for 2nd ordered request on building are:
      | up | false |
    And the 2nd ordered request is executed on building
    And a 3rd ordered POST request to /calls-unanswered/main/ask on building
    And a request payload using an application/json empty content template for 3rd ordered request on building
    And the request payload properties for 3rd ordered request on building are:
      | system    | printer                |
      | path      | /unanswered/slips      |
      | body.text | Emma, reserved for Ada |
    When the 3rd ordered request is executed on building
    Then the 3rd ordered response status code is 504 on building
    And the response payload properties for 3rd ordered response on building are:
      | error.message | unknown: "printer" was asked and did not answer, so nobody knows whether it was done |
    And the mocked POST request to path /printer/unanswered/slips named slip was received by printer
    And the mocked request named slip on printer was received exactly 1 time

  Scenario: With a connection the cloud has the building's server print, and whoever asked is told
    Given the building service with the following properties:
      | url | http://127.0.0.1:8764 |
    And a POST request to /_admin/apps/calls-passed/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact               | roaming-lookout@1.0.0 |
      | config.outside.printer | {}                    |
    And the request is executed
    And the appd command is run with 'enrol calls-passed default --node http://127.0.0.1:8764 --scopes main --asks printer'
    And a POST request to /_edge/nodes/default/sync on building
    And the request is executed on building
    And a 2nd ordered POST request to /calls-passed/main/ask
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system    | printer                     |
      | path      | /calls-passed/slips         |
      | body.text | Persuasion, back on the 2nd |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response payload properties for 2nd ordered response are:
      | printed | Persuasion, back on the 2nd |
    And the mocked POST request to path /printer/calls-passed/slips named slip was received by printer
    And the mocked request named slip on printer was received exactly 1 time

  Scenario: Where no server with the printer is connected the cloud says so, and the slip is not printed later
    Given the building service with the following properties:
      | url | http://127.0.0.1:8765 |
    And a POST request to /_admin/apps/calls-nobody/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact               | roaming-lookout@1.0.0 |
      | config.outside.printer | {}                    |
    And the request is executed
    And the appd command is run with 'enrol calls-nobody default --node http://127.0.0.1:8765 --scopes main --asks printer'
    And a POST request to /_edge/nodes/default/sync on building
    And the request is executed on building
    And a 2nd ordered POST request to /calls-nobody/main/ask
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system    | printer                       |
      | path      | /calls-nobody/slips           |
      | body.text | Emma, while the line is there |
    And the 2nd ordered request is executed
    And a 2nd ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 2nd ordered request on building
    And the request payload properties for 2nd ordered request on building are:
      | up | false |
    And the 2nd ordered request is executed on building
    And a 3rd ordered POST request to /calls-nobody/main/ask
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | system    | printer                     |
      | path      | /calls-nobody/slips         |
      | body.text | Emma, while nobody is there |
    And the 3rd ordered request is executed
    And a 3rd ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 3rd ordered request on building
    And the request payload properties for 3rd ordered request on building are:
      | up | true |
    And the 3rd ordered request is executed on building
    And a 4th ordered POST request to /_edge/nodes/default/sync on building
    And the 4th ordered request is executed on building
    And a 4th ordered POST request to /calls-nobody/main/ask
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | system    | printer                |
      | path      | /calls-nobody/slips    |
      | body.text | Emma, once somebody is |
    When the 4th ordered request is executed
    Then the 2nd ordered response status code is 201
    And the 3rd ordered response status code is 503
    And the 4th ordered response status code is 201
    And the response payload property printed is "Emma, once somebody is" for 4th ordered response
    And the mocked POST request to path /printer/calls-nobody/slips named slips was received by printer
    And the mocked request named slips on printer was received exactly 2 times

  Scenario: A server that was not enrolled to ask a system does not, although somebody said on it where that is
    Given the building service with the following properties:
      | url | http://127.0.0.1:8766 |
    And a POST request to /_admin/apps/calls-unnamed/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact               | roaming-lookout@1.0.0 |
      | config.outside.printer | {}                    |
    And the request is executed
    And the appd command is run with 'enrol calls-unnamed default --node http://127.0.0.1:8766 --scopes main'
    And a POST request to /_edge/nodes/default/sync on building
    And the request is executed on building
    And a 2nd ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 2nd ordered request on building
    And the request payload properties for 2nd ordered request on building are:
      | up | false |
    And the 2nd ordered request is executed on building
    And a 3rd ordered POST request to /calls-unnamed/main/ask on building
    And a request payload using an application/json empty content template for 3rd ordered request on building
    And the request payload properties for 3rd ordered request on building are:
      | system    | printer                |
      | path      | /calls-unnamed/slips   |
      | body.text | Emma, by somebody else |
    When the 3rd ordered request is executed on building
    Then the 3rd ordered response status code is 503 on building
    And the response payload properties for 3rd ordered response on building are:
      | error.code    | OFFLINE                                 |
      | error.message | only the origin asks "printer" anything |
    And the mocked POST request to path /printer/calls-unnamed/slips named slip on printer was not received

  @asvs:8.3.1
  Scenario: What a machine says it was told by a system that it was not enrolled to ask is not believed, and a person looks at it
    Given a POST request to /_admin/apps/calls-strayed/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact               | roaming-lookout@1.0.0 |
      | config.outside.printer | {}                    |
    And the request is executed
    And the appd command is run with 'enrol calls-strayed calls-strayed-machine --key D+w6PPTgyi4Q+zW11goz5/oNYSk6QEQQaUKPZrY7Gng= --scopes main'
    And a 2nd ordered GET request to /_admin/apps/calls-strayed/claims
    And a 3rd ordered GET request to /calls-strayed/main/notes/slip
    When the helper command is run with 'replay calls-strayed main POST /notes/slip --key acceptance/keys/stranger.json --id 5c1e7d20-8b4f-4a36-9e02-7f1a3c5b9d84 --body @acceptance/payloads/slip.json --inputs @acceptance/payloads/slip-heard.json'
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the helper command's output has the following properties:
      | status          | 403          |
      | body.error.code | NOT_ENROLLED |
    And the response payload properties for 2nd ordered response are:
      | claims[0].state  | refused                                                                                                                    |
      | claims[0].path   | /notes/slip                                                                                                                |
      | claims[0].reason | "printer" was asked to change something there, by a machine that the operator did not enroll to ask it: look what was done |
    And the response payload property heard is null for 3rd ordered response
    And the mocked POST request to path /printer/calls-strayed/slips named slip on printer was not received

  Scenario: What comes to something else in the cloud is kept for a person, who reads what was printed
    Given the building service with the following properties:
      | url | http://127.0.0.1:8767 |
    And a POST request to /_admin/apps/calls-otherwise/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact               | roaming-lookout@1.0.0 |
      | config.outside.printer | {}                    |
    And the request is executed
    And the appd command is run with 'enrol calls-otherwise default --node http://127.0.0.1:8767 --scopes main --asks printer'
    And a POST request to /_edge/nodes/default/sync on building
    And the request is executed on building
    And a 2nd ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 2nd ordered request on building
    And the request payload properties for 2nd ordered request on building are:
      | up | false |
    And the 2nd ordered request is executed on building
    And a 3rd ordered POST request to /calls-otherwise/main/notes/slip on building
    And a request payload using an application/json empty content template for 3rd ordered request on building
    And the request payload properties for 3rd ordered request on building are:
      | system    | printer                |
      | path      | /calls-otherwise/slips |
      | body.text | Emma, reserved for Ada |
    And the 3rd ordered request is executed on building
    # Somebody else took the name in the cloud meanwhile.
    And a 2nd ordered POST request to /calls-otherwise/main/notes/slip
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | for | Paul |
    And the 2nd ordered request is executed
    And a 4th ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 4th ordered request on building
    And the request payload properties for 4th ordered request on building are:
      | up | true |
    When the 4th ordered request is executed on building
    And the helper command is run with 'until /_admin/apps/calls-otherwise/claims claims.0.state=refused --each http://127.0.0.1:8767/_edge/nodes/default/sync --within 60'
    Then the 3rd ordered response status code is 201 on building
    And the helper command's output has the following properties:
      | claims[0].state | refused     |
      | claims[0].path  | /notes/slip |
      | claims[1]       | undefined   |
    And the helper command's output has a line matching 'it came to something else than where it was done first, and there .{2}printer.{2} was asked, and answered .*Emma, reserved for Ada'
    And the mocked POST request to path /printer/calls-otherwise/slips named slip was received by printer
    And the mocked request named slip on printer was received exactly 1 time
