Feature: A component asks itself for a part of what it answers
  What a component answers is remembered as long as all is as it was that it went by. One that puts much together asks
  itself for each part, and then each of them is remembered by itself: where one has changed, the others are not made
  again. It is asked by whoever looks, so it says to each person what is theirs; and it goes on with no connection.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |

  Scenario: Each person is told what is theirs, and what was written since
    Given a PUT request to /_admin/apps/itself-each/composition
    And a request payload using an application/json empty content template
    And the request payload property scopes.main.components.greeter.artifact is "greeter@1.0.0"
    And the request is executed
    And a 2nd ordered GET request to /itself-each/main/greeter/card
    And the request header authorization is "Bearer ada" for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /itself-each/main/greeter/book
    And the request header authorization is "Bearer grace" for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /itself-each/main/greeter/card
    And the request header authorization is "Bearer grace" for 4th ordered request
    And a 5th ordered GET request to /itself-each/main/greeter/card
    And the request header authorization is "Bearer ada" for 5th ordered request
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | written.words  | Welcome, ada |
      | written.signed | []           |
    And the response payload properties for 4th ordered response are:
      | written.words     | Welcome, grace |
      | written.signed[0] | grace          |
    And the response payload properties for 5th ordered response are:
      | written.words     | Welcome, ada |
      | written.signed[0] | grace        |

  Scenario: So it does at a node that has no connection
    Given a PUT request to /_admin/apps/itself-away/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact | greeter@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/itself-away on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | itself-away     |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/itself-away/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/itself-away/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@itself-away/itself-away/main/greeter/book on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request header authorization is 'Bearer emma' for 4th ordered request on edge
    And the request header idempotency-key is 'itself-emma-1' for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered GET request to /@itself-away/itself-away/main/greeter/card on edge
    And the request header authorization is 'Bearer emma' for 5th ordered request on edge
    And a 6th ordered GET request to /@itself-away/itself-away/main/greeter/card on edge
    And the request header authorization is 'Bearer paul' for 6th ordered request on edge
    When the 5th ordered request is executed on edge
    And the 6th ordered request is executed on edge
    Then the response payload properties for 5th ordered response on edge are:
      | written.words     | Welcome, emma |
      | written.signed[0] | emma          |
    And the response payload properties for 6th ordered response on edge are:
      | written.words     | Welcome, paul |
      | written.signed[0] | emma          |
