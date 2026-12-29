Feature: An origin that takes its time is told all the same
  A node asks whether the origin is there before somebody waits for it, and waits for that no longer than
  a person would. An origin that answers, but later than that, is out of reach for whoever asks something. It is
  not out of reach for the node itself, which has time: what was decided here gets there, however long each answer takes.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the wire fault proxy with the following properties:
      | url | http://127.0.0.1:8474 |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  Scenario: What was done with no connection arrives, though each answer takes three seconds
    Given a PUT request to /_admin/apps/late-line/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.letters.artifact | chain-letter@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/late-line on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | http://127.0.0.1:8812 |
      | app    | late-line             |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/late-line/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/late-line/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@late-line/late-line/main/letters on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | id | first   |
      | by | ["ada"] |
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /@late-line/late-line/main/letters on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | id | second  |
      | by | ["ada"] |
    And the 5th ordered request is executed on edge
    And the late-line connection is slowed by 3s
    And a 6th ordered POST request to /_edge/nodes/late-line/link on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload properties for 6th ordered request on edge are:
      | up | true |
    And a 2nd ordered GET request to /late-line/main/desks/ada
    When the 6th ordered request is executed on edge
    And the helper command is run with 'until ${sys:edge.url}/_edge/nodes/late-line outbox.pending=0 --within 90'
    And the 2nd ordered request is executed
    Then the 4th ordered response status code is 201 on edge
    And the 5th ordered response status code is 201 on edge
    And the helper command's exit code is 0
    And the response payload properties for 2nd ordered response are:
      | has[0] | first     |
      | has[1] | second    |
      | has[2] | undefined |
