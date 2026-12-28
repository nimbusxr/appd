@kafka
Feature: Messages are read, looked for and sent
  Nobody waits until all of a topic was searched: each answer says how far it has come, and where to go on.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    # What Level says is compared with what any other program finds in the same Kafka.
    And the small kafka service with the following properties:
      | brokers | ${sys:kafka.brokers} |

  Scenario: A message that is sent is found by any program that reads there
    Given a PUT request to /_admin/apps/level-sent/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-sent/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | sent |
      | partitions | 1    |
      | copies     | 1    |
    And the 2nd ordered request is executed
    And the sent kafka topic client
    And a 3rd ordered POST request to /level-sent/main/clusters/direct/topics/sent/messages
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | messages                     | [{ "headers": [{}] }] |
      | messages[0].key              | book-7                |
      | messages[0].value            | "{"title":"Emma"}"    |
      | messages[0].headers[0].name  | source                |
      | messages[0].headers[0].value | by hand               |
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 200
    And the response payload properties for 3rd ordered response are:
      | sent[0].partition | 0 |
      | sent[0].offset    | 0 |
    And the sent kafka event named emma key is book-7
    And the sent kafka event named emma payload properties are:
      | title | Emma |
    And the sent kafka event named emma headers are:
      | source | by hand |

  Scenario: What another program has published is shown
    Given a PUT request to /_admin/apps/level-published/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-published/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | published |
      | partitions | 1         |
      | copies     | 1         |
    And the 2nd ordered request is executed
    And the published kafka topic client
    And a published kafka event
    And the published kafka event key is book-9
    And the published kafka event payload is a published.json resource
    And the published kafka event is published
    And a 3rd ordered GET request to /level-published/main/clusters/direct/topics/published/messages
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 200
    And the response payload properties for 3rd ordered response are:
      | messages.length()      | 1                                   |
      | messages[0].key.text   | book-9                              |
      | messages[0].value.as   | json                                |
      | messages[0].value.text | "{"title":"Persuasion","copies":3}" |

  Scenario: A message is found by a field of its value
    Given a PUT request to /_admin/apps/level-found/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-found/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | found |
      | partitions | 2     |
      | copies     | 1     |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-found/main/clusters/direct/topics/found/messages
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | messages          | [{}, {}]               |
      | messages[0].key   | a                      |
      | messages[0].value | "{"loan":{"days":14}}" |
      | messages[1].key   | b                      |
      | messages[1].value | "{"loan":{"days":28}}" |
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /level-found/main/clusters/direct/topics/found/messages?field=loan.days%3E20
    When the 4th ordered request is executed
    Then the 4th ordered response status code is 200
    And the response payload properties for 4th ordered response are:
      | messages.length()    | 1     |
      | messages[0].key.text | b     |
      | looked.records       | 2     |
      | more                 | false |

  Scenario: A message is found in all topics by its key, with who has read it
    Given a PUT request to /_admin/apps/level-where/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-where/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | asked-for |
      | partitions | 2         |
      | copies     | 1         |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-where/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | name       | lent |
      | partitions | 2    |
      | copies     | 1    |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /level-where/main/clusters/direct/topics/asked-for/messages
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | messages          | [{}]    |
      | messages[0].key   | loan-31 |
      | messages[0].value | asked   |
    And the 4th ordered request is executed
    And a 5th ordered POST request to /level-where/main/clusters/direct/topics/lent/messages
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | messages          | [{}]    |
      | messages[0].key   | loan-31 |
      | messages[0].value | lent    |
    And the 5th ordered request is executed
    And a 6th ordered POST request to /level-where/main/clusters/direct/groups/lenders/offsets
    And a request payload using an application/json empty content template for 6th ordered request
    And the request payload properties for 6th ordered request are:
      | new   | true      |
      | topic | asked-for |
      | to    | latest    |
    And the 6th ordered request is executed
    And a 7th ordered GET request to /level-where/main/clusters/direct/where?key=loan-31&topics=asked-for,lent
    When the 7th ordered request is executed
    Then the 7th ordered response status code is 200
    And the response payload properties for 7th ordered response are:
      | messages.length()           | 2         |
      | messages[0].topic           | asked-for |
      | messages[0].groups[0].group | lenders   |
      | messages[0].groups[0].read  | true      |
      | messages[1].topic           | lent      |
