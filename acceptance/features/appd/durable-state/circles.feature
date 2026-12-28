Feature: Requests that would wait for each other for good do not
  A record does one thing after another, and while it asks another record it does nothing else. That is what
  makes it safe to look first and to store afterwards. But a request that comes back to a record it is still
  in would wait for itself, and two requests that each have the record which the other one needs would wait for
  each other. The first is refused at once, and whoever sent it is told which way it went round. Of the
  two, one gives way after a few seconds, and the other goes on. Nobody else who wants one of these records
  waits any longer than that.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |

  Scenario: A request that comes back to a record it is still in is refused, and nothing of it is stored
    Given a PUT request to /_admin/apps/circles-round/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.letters.artifact | chain-letter@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /circles-round/main/letters
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | id | round                 |
      | by | ["anna","ben","anna"] |
    And a 3rd ordered GET request to /circles-round/main/desks/anna
    And a 4th ordered GET request to /circles-round/main/desks/ben
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 2nd ordered response status code is 508
    And the response payload properties for 2nd ordered response are:
      | error.code    | CIRCLE                                        |
      | error.message | desk/anna asks desk/ben, which asks desk/anna |
    And the 3rd ordered response status code is 200
    And the response payload property has[0] is undefined for 3rd ordered response
    And the 4th ordered response status code is 200
    And the response payload property has[0] is undefined for 4th ordered response

  Scenario: It is refused as a whole, whatever a component on the way would make of that
    Given a PUT request to /_admin/apps/circles-careless/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.letters.artifact | chain-letter@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /circles-careless/main/letters
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | id       | round                 |
      | by       | ["anna","ben","anna"] |
      | careless | true                  |
    And a 3rd ordered GET request to /circles-careless/main/desks/anna
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 508
    And the response payload property error.code is 'CIRCLE' for 2nd ordered response
    And the 3rd ordered response status code is 200
    And the response payload property has[0] is undefined for 3rd ordered response

  Scenario: Somebody who only looks is told the same
    Given a PUT request to /_admin/apps/circles-look/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.letters.artifact | chain-letter@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /circles-look/main/letters?id=round&by=anna,anna
    And a 3rd ordered GET request to /circles-look/main/desks/anna
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 508
    And the response payload properties for 2nd ordered response are:
      | error.code    | CIRCLE                |
      | error.message | desk/anna asks itself |
    And the 3rd ordered response status code is 200

  Scenario: Of two requests that wait for each other, the one that only looks is told to ask again
    Given a PUT request to /_admin/apps/circles-crossing/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.letters.artifact | chain-letter@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /circles-crossing/main/desks/anna
    And a 3rd ordered GET request to /circles-crossing/main/desks/ben
    When the helper command is run with 'overlap acceptance/features/appd/durable-state/there.json acceptance/features/appd/durable-state/look-back.json'
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the helper command's output has the following properties:
      | first.status           | 201     |
      | first.body             | arrived |
      | second.status          | 503     |
      | second.body.error.code | CROSSED |
    And the response payload properties for 2nd ordered response are:
      | has[0] | there     |
      | has[1] | undefined |
    And the response payload properties for 3rd ordered response are:
      | has[0] | there     |
      | has[1] | undefined |

  Scenario: Two changes that wait for each other are both made, one after the other
    Given a PUT request to /_admin/apps/circles-changes/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.letters.artifact | chain-letter@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /circles-changes/main/desks/anna
    And a 3rd ordered GET request to /circles-changes/main/desks/ben
    When the helper command is run with 'overlap acceptance/features/appd/durable-state/send-there.json acceptance/features/appd/durable-state/send-back.json'
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the helper command's output has the following properties:
      | first.status  | 201     |
      | first.body    | arrived |
      | second.status | 201     |
      | second.body   | arrived |
    And the response payload properties for 2nd ordered response are:
      | has[0] | back  |
      | has[1] | there |
    And the response payload properties for 3rd ordered response are:
      | has[0] | back  |
      | has[1] | there |

  Scenario: A device that cannot reach the origin refuses it in the same words, and keeps nothing of it
    Given a PUT request to /_admin/apps/circles-device/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.letters.artifact | chain-letter@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/circles-device on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | circles-device  |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/circles-device/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/circles-device/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@circles-device/circles-device/main/letters on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | id | round                 |
      | by | ["anna","ben","anna"] |
    And a 5th ordered GET request to /@circles-device/circles-device/main/letters?id=looked&by=anna,ben,anna on edge
    And a 6th ordered GET request to /@circles-device/circles-device/main/desks/anna on edge
    When the 4th ordered request is executed on edge
    And the 5th ordered request is executed on edge
    And the 6th ordered request is executed on edge
    Then the 4th ordered response status code is 508 on edge
    And the response payload properties for 4th ordered response on edge are:
      | error.code    | CIRCLE                                        |
      | error.message | desk/anna asks desk/ben, which asks desk/anna |
    And the 5th ordered response status code is 508 on edge
    And the 6th ordered response status code is 200 on edge
    And the response payload property has[0] is undefined for 6th ordered response on edge
