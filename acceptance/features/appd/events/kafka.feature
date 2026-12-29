@cloud @kafka
Feature: Other systems hear in Kafka what happened in an application
  A component says that something happened, and goes on. appd keeps that in the same step as the news that the change is
  over, and workerd writes the step into the application's bucket as it writes everything. A connector in Kafka Connect
  reads it there. So the application waits for nobody, and what others hear did happen, once. In which order they hear of
  two things nobody promises. The connector is a sample beside appd (examples/kafka/connector), and shows here what appd keeps.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the connect service with the following properties:
      | url | ${sys:connect.url} |
    And the small kafka service with the following properties:
      | brokers | ${sys:kafka.brokers} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 2m                |

  Scenario: What happened is a message, and what is sent twice happened once
    Given a POST request to /_admin/apps/events-twice/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
      | name     | steps           |
    And the request is executed
    And a PUT request to /connectors/events-twice/config on connect
    And a request payload using an application/json payloads/connector.json resource for request on connect
    And the request payload property applications is 'events-twice' for request on connect
    And the request is executed on connect
    And the events-twice.steps kafka topic client
    And a 2nd ordered POST request to /events-twice/main/steps
    And the request header idempotency-key is 'events-twice-1' for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | ms    | 0      |
      | about | walk-7 |
    And a 3rd ordered POST request to /events-twice/main/steps
    And the request header idempotency-key is 'events-twice-1' for 3rd ordered request
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | ms    | 0      |
      | about | walk-7 |
    And a 4th ordered POST request to /events-twice/main/steps
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | ms    | 0      |
      | about | walk-8 |
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    # (Two events may arrive in any order. So the next thing happens once this one was heard.)
    And the events-twice.steps kafka event named walked metadata is:
      | offset | 0 |
    And the 4th ordered request is executed
    Then the response header idempotency-replayed is '"true"' for 3rd ordered response
    And the events-twice.steps kafka event named walked key is walk-7
    And the events-twice.steps kafka event named walked payload properties are:
      | first | 1 |
    And the events-twice.steps kafka event named walked headers are:
      | type      | steps.taken |
      | component | main/steps  |
    # The next one follows at once: the second time nothing was told.
    And the events-twice.steps kafka event named next key is walk-8
    And the events-twice.steps kafka event named next metadata is:
      | offset | 1 |

  Scenario: What came to nothing is told to nobody
    Given a POST request to /_admin/apps/events-refused/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
      | name     | steps           |
    And the request is executed
    And a PUT request to /connectors/events-refused/config on connect
    And a request payload using an application/json payloads/connector.json resource for request on connect
    And the request payload property applications is 'events-refused' for request on connect
    And the request is executed on connect
    And the events-refused.steps kafka topic client
    And a 2nd ordered POST request to /events-refused/main/steps
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | ms     | 0      |
      | about  | walk-1 |
      | refuse | true   |
    And a 3rd ordered POST request to /events-refused/main/steps
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | ms    | 0      |
      | about | walk-2 |
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 409
    And the events-refused.steps kafka event named only key is walk-2
    And the events-refused.steps kafka event named only metadata is:
      | offset | 0 |

  Scenario: What was done with no connection is told when it arrives, once
    Given a PUT request to /connectors/events-late/config on connect
    And a request payload using an application/json payloads/connector.json resource for request on connect
    And the request payload property applications is 'events-late' for request on connect
    And the request is executed on connect
    And the events-late.steps kafka topic client
    And a POST request to /events-late/main/steps
    And the request header x-subject is 'robin'
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | ms    | 0    |
      | about | here |
    # A tablet without a connection takes three steps, and sends them when it is back.
    When the scene command is run with 'rollout.mjs pulled events-late'
    And the events-late.steps kafka event named third metadata is:
      | offset | 2 |
    And the request is executed
    Then the response status code is 201
    And the events-late.steps kafka event named one key is tally
    And the events-late.steps kafka event named one payload properties are:
      | first | 1 |
    And the events-late.steps kafka event named two key is tally
    And the events-late.steps kafka event named two payload properties are:
      | first | 2 |
    And the events-late.steps kafka event named three key is tally
    And the events-late.steps kafka event named three payload properties are:
      | first | 3 |
    # So there were these three before it, and no more.
    And the events-late.steps kafka event named after key is here
    And the events-late.steps kafka event named after metadata is:
      | offset | 3 |
