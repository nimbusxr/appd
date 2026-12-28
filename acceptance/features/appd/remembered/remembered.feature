Feature: What is said again is what would have been said
  A component goes by what it is asked and what it is told, and by nothing else. So for somebody who
  only looks, appd asks what the component asked the last time, for whoever looks now, and lets it run
  only where one of the answers is another. That is quicker, and nobody may ever notice anything else:
  nobody is shown what is somebody else's, nor anything that is not so any more. A component that goes
  by something else as well is found out, and its team is told.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |

  Scenario: Nobody is shown what somebody else was told
    Given a PUT request to /_admin/apps/remembered-each/composition
    And a request payload using an application/json empty content template
    And the request payload property scopes.main.components.greeter.artifact is "greeter@1.0.0"
    And the request is executed
    And a 2nd ordered GET request to /remembered-each/main/greeter
    And the request header authorization is "Bearer ada" for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered GET request to /remembered-each/main/greeter
    And the request header authorization is "Bearer ada" for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /remembered-each/main/greeter
    And the request header authorization is "Bearer grace" for 4th ordered request
    And a 5th ordered GET request to /remembered-each/main/greeter
    And the request header authorization is "Bearer ada" for 5th ordered request
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the response payload property hello is "ada" for 3rd ordered response
    And the response payload property hello is "grace" for 4th ordered response
    And the response payload property hello is "ada" for 5th ordered response

  Scenario: What was written is there for whoever looks next
    Given a PUT request to /_admin/apps/remembered-book/composition
    And a request payload using an application/json empty content template
    And the request payload property scopes.main.components.greeter.artifact is "greeter@1.0.0"
    And the request is executed
    And a 2nd ordered GET request to /remembered-book/main/greeter/book
    And the request header authorization is "Bearer grace" for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered GET request to /remembered-book/main/greeter/book
    And the request header authorization is "Bearer grace" for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /remembered-book/main/greeter/book
    And the request header authorization is "Bearer ada" for 4th ordered request
    And a 5th ordered GET request to /remembered-book/main/greeter/book
    And the request header authorization is "Bearer grace" for 5th ordered request
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the response payload properties for 3rd ordered response are:
      | signed | [] |
    And the 4th ordered response status code is 201
    And the response payload property signed[0] is "ada" for 5th ordered response

  Scenario: What another component adds shows as soon as it is there
    Given a PUT request to /_admin/apps/remembered-board/composition
    And a request payload using an application/json empty content template
    And the request payload property scopes.main.components.board.artifact is "noticeboard@1.0.0"
    And the request is executed
    And a 2nd ordered GET request to /remembered-board/main/board/today
    And the 2nd ordered request is executed
    And a 3rd ordered GET request to /remembered-board/main/board/today
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /_admin/apps/remembered-board/scopes/main/components
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | artifact   | pinner@1.0.0                                                |
      | config.pin | [{"operation":"note","id":"forecast","data":{"page":null}}] |
    And a 5th ordered GET request to /remembered-board/main/board/today
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the response payload properties for 3rd ordered response are:
      | notes | [] |
    And the response payload property notes[0] is "forecast" for 5th ordered response

  Scenario: A component that goes by something it keeps to itself is found out, and its team is told
    Given a POST request to /_admin/apps/remembered-hoarder/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | hoarder@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/remembered-hoarder
    When the helper command is run with 'until /remembered-hoarder/main/hoarder asked=3 --within 60'
    And the 2nd ordered request is executed
    Then the helper command's output has the following properties:
      | asked | 3 |
    And the response payload properties for 2nd ordered response are:
      | alwaysRuns[0].component | main/hoarder                                                                                                                 |
      | alwaysRuns[0].artifact  | hoarder@1.0.0                                                                                                                |
      | alwaysRuns[0].why       | it was asked the same and told the same, and said something else: it goes by something it keeps from one request to the next |
