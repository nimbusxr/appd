@building
Feature: What a building's server holds follows what it is enrolled for, while it runs
  A building's server answers for the parts of an application that the operator enrolled it for, also while the building is cut
  off. Which these are changes when a building is given another department, or loses one. The operator says so with the command
  that enrolled it. The server hears of it by itself, takes what it needs and lets go of the rest, and nobody who works at it
  notices. What was done there before it heard goes to the cloud first.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 2m                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  Scenario: A server that is given one more part of the application answers for that too once it is cut off
    Given the building service with the following properties:
      | url | http://127.0.0.1:8769 |
    And a PUT request to /_admin/apps/moves-in/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact  | turns@1.0.0 |
      | scopes.annex.components.desk.artifact | turns@1.0.0 |
    And the request is executed
    And the appd command is run with 'enrol moves-in default --node http://127.0.0.1:8769 --scopes main'
    And the helper command is run with 'until http://127.0.0.1:8769/_edge/nodes/default generation>0 behind=false'
    And a POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for request on building
    And the request payload properties for request on building are:
      | up | false |
    And a 2nd ordered POST request to /moves-in/annex/turns on building
    And a request payload using an application/json empty content template for 2nd ordered request on building
    And the request payload properties for 2nd ordered request on building are:
      | for | Emma |
    And a 2nd ordered GET request to /moves-in/annex/turns
    When the helper command is run with 'during http://127.0.0.1:8769/moves-in/main/turns --people 3 --body {"for":"Ada"} --do "appd enrol moves-in default --node http://127.0.0.1:8769 --scopes main,annex; until http://127.0.0.1:8769/_edge/nodes/default scopes.1=annex behind=false"'
    And the request is executed on building
    And the 2nd ordered request is executed on building
    And the 2nd ordered request is executed
    Then the helper command's output has the following properties:
      | not[0]           | undefined |
      | before.status[0] | 201       |
      | before.status[1] | undefined |
      | after.status[0]  | 201       |
      | after.status[1]  | undefined |
    And the 2nd ordered response status code is 201 on building
    And the response payload properties for 2nd ordered response on building are:
      | turn | 1    |
      | for  | Emma |
    And the response payload property taken[0] is undefined for 2nd ordered response

  Scenario: A part of the application is taken from a server that is cut off, and what was done there before it heard is not lost
    Given the building service with the following properties:
      | url | http://127.0.0.1:8770 |
    And a PUT request to /_admin/apps/moves-out/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact  | turns@1.0.0 |
      | scopes.annex.components.desk.artifact | turns@1.0.0 |
    And the request is executed
    And the appd command is run with 'enrol moves-out default --node http://127.0.0.1:8770 --scopes main,annex'
    And the helper command is run with 'until http://127.0.0.1:8770/_edge/nodes/default scopes.1=annex behind=false'
    And a POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for request on building
    And the request payload properties for request on building are:
      | up | false |
    And the request is executed on building
    And a 2nd ordered POST request to /moves-out/annex/turns on building
    And a request payload using an application/json empty content template for 2nd ordered request on building
    And the request payload properties for 2nd ordered request on building are:
      | for | Emma |
    And the 2nd ordered request is executed on building
    And the appd command is run with 'enrol moves-out default --node http://127.0.0.1:8770 --scopes main'
    And a 3rd ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 3rd ordered request on building
    And the request payload properties for 3rd ordered request on building are:
      | up | true |
    And a 4th ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 4th ordered request on building
    And the request payload properties for 4th ordered request on building are:
      | up | false |
    And a 5th ordered GET request to /moves-out/annex/turns on building
    And a 2nd ordered GET request to /moves-out/annex/turns
    When the 3rd ordered request is executed on building
    And the helper command is run with 'until http://127.0.0.1:8770/_edge/nodes/default scopes.1=undefined behind=false outbox.pending=0'
    And the 2nd ordered request is executed
    And the 4th ordered request is executed on building
    And the 5th ordered request is executed on building
    Then the response payload properties for 2nd ordered response are:
      | taken[0].turn | 1         |
      | taken[0].for  | Emma      |
      | taken[1]      | undefined |
      | rung          | 1         |
    And the helper command's output has the following properties:
      | scopes[0]     | main                  |
      | scopes[1]     | undefined             |
      | components[0] | main/desk turns@1.0.0 |
      | components[1] | undefined             |
    And the 5th ordered response status code is 503 on building
