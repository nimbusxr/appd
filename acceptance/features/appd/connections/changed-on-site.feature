@building
Feature: What is set on a server in a building may change while people work there
  Another printer comes in the place of the one that broke, or a provider gives out another key. An operator writes that into the file on the
  server, and that is all: the server goes by it a moment later. It is not stopped for that, nobody is refused meanwhile, and what was being
  printed comes out where it began, once.

  A file that is not in order changes nothing. The server goes on with the last one that was, and whoever looks after it sees what is wrong.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the provider service with the following properties:
      | url | ${sys:provider.url} |
    # The printers (models/mappings/printer.json), one of them upstairs.
    And the mocked printer service with the following properties:
      | url | ${sys:models.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |
    # An operator puts a file on a server, and nobody else may read it there.
    And the install command with the following properties:
      | command | install -m 600 |
      | dir     | .              |

  Scenario: The next slip comes out at the new printer, the one that is being printed where it began, and a payment goes by the new key
    Given the building service with the following properties:
      | url | http://127.0.0.1:8771 |
    And a POST request to /_admin/apps/calls-moved/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                            | roaming-lookout@1.0.0             |
      | config.outside.printer              | {}                                |
      | config.outside.labels               | {}                                |
      | config.outside.payments.url         | http://provider.localhost:8789/v1 |
      | config.outside.payments.key.$secret | made-up/set-at-the-cloud-payments |
      | config.outside.payments.idempotent  | true                              |
    And the request is executed
    And the appd command is run with 'enrol calls-moved default --node http://127.0.0.1:8771 --scopes main --asks printer,labels,payments'
    And a POST request to /_edge/nodes/default/sync on building
    And the request is executed on building
    And a 2nd ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 2nd ordered request on building
    And the request payload properties for 2nd ordered request on building are:
      | up | false |
    And the 2nd ordered request is executed on building
    And a 3rd ordered POST request to /calls-moved/main/errands/first on building
    And a request payload using an application/json empty content template for 3rd ordered request on building
    And the request payload properties for 3rd ordered request on building are:
      | system    | printer        |
      | path      | /in-hand/slips |
      | body.text | Emma           |
    And the 3rd ordered request is executed on building
    And the helper command is run with 'until ${sys:models.url}/printer/in-hand asked=1 --within 30'
    And a 4th ordered POST request to /calls-moved/main/ask on building
    And a request payload using an application/json empty content template for 4th ordered request on building
    And the request payload properties for 4th ordered request on building are:
      | system    | printer            |
      | path      | /calls-moved/slips |
      | body.text | Persuasion         |
    And a 5th ordered POST request to /calls-moved/main/ask on building
    And a request payload using an application/json empty content template for 5th ordered request on building
    And the request payload properties for 5th ordered request on building are:
      | system                  | payments         |
      | path                    | /payment_intents |
      | body.amount             | 450              |
      | body.payment_method     | tok_visa         |
      | body.metadata.reference | calls-moved      |
    And a GET request to /books/set-on-the-server-moved on provider
    When the install command is run with 'keys/building-moved.json .axx/buildings/calls-moved.json'
    And the helper command is run with 'until http://127.0.0.1:8771/_edge/nodes/default asks.labels=true --within 30'
    And the 4th ordered request is executed on building
    And the 5th ordered request is executed on building
    And the request is executed on provider
    And the helper command is run with 'until http://127.0.0.1:8771/calls-moved/main/notes/first "heard.printed=where it began" --within 30'
    Then the install command's exit code is 0
    And the 4th ordered response status code is 201 on building
    And the response payload property printed is "Persuasion, upstairs" for 4th ordered response on building
    And the mocked POST request to path /printer-upstairs/calls-moved/slips named upstairs was received by printer
    And the mocked request named upstairs on printer was received exactly 1 time
    And the helper command's output has the following properties:
      | heard.printed | where it began |
    And the mocked POST request to path /printer/in-hand/slips named in-hand was received by printer
    And the mocked request named in-hand on printer was received exactly 1 time
    And the 5th ordered response status code is 201 on building
    And the response payload properties for response on provider are:
      | charges | 1   |
      | charged | 450 |

  Scenario: A file that would send a key in the clear changes nothing, and appd says what is wrong with it
    Given the building service with the following properties:
      | url | http://127.0.0.1:8772 |
    And a POST request to /_admin/apps/calls-garbled/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact               | roaming-lookout@1.0.0 |
      | config.outside.printer | {}                    |
    And the request is executed
    And the appd command is run with 'enrol calls-garbled default --node http://127.0.0.1:8772 --scopes main --asks printer'
    And a POST request to /_edge/nodes/default/sync on building
    And the request is executed on building
    And a 2nd ordered POST request to /calls-garbled/main/ask on building
    And a request payload using an application/json empty content template for 2nd ordered request on building
    And the request payload properties for 2nd ordered request on building are:
      | system    | printer              |
      | path      | /calls-garbled/slips |
      | body.text | Emma                 |
    When the install command is run with 'keys/building-refused.json .axx/buildings/calls-garbled.json'
    And the helper command is run with 'until /_admin/apps/calls-garbled/embeds enrolled.nodes.0.problem.length>0 --within 30'
    And the 2nd ordered request is executed on building
    And the appd command is run with 'embeds calls-garbled enrolled'
    Then the install command's exit code is 0
    And the 2nd ordered response status code is 201 on building
    And the response payload property printed is "Emma" for 2nd ordered response on building
    And the mocked POST request to path /printer/calls-garbled/slips named slip was received by printer
    And the mocked request named slip on printer was received exactly 1 time
    And the appd command's output has a line matching '  default: \S+/calls-garbled.json: "payments" is asked with a key, and its address is not https. Until it is in order, the server goes by the last one that was'
