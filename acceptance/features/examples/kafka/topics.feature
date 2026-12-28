@kafka
Feature: Topics are made and deleted, and whoever does it knows before what will happen
  Each change can be tried first: Kafka itself says whether it would do it, and nothing happens. What Kafka does not
  take is said beside the field it is about.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A topic that is made is there, with what was asked for
    Given a PUT request to /_admin/apps/level-made/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-made/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | made                            |
      | partitions | 3                               |
      | copies     | 2                               |
      | settings   | { "retention.ms": "604800000" } |
    And a 3rd ordered GET request to /level-made/main/clusters/direct/topics/made
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 3rd ordered response are:
      | copies              | 2         |
      | partitions.length() | 3         |
      | keepMs              | 604800000 |
      | cleanup             | delete    |

  Scenario: A topic that is only tried is not made
    Given a PUT request to /_admin/apps/level-tried/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-tried/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | only-tried |
      | partitions | 3          |
      | copies     | 2          |
      | try        | true       |
    And a 3rd ordered GET request to /level-tried/main/clusters/direct/topics/only-tried
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the 3rd ordered response status code is 404
    And the response payload properties for 3rd ordered response are:
      | error.message | There is no topic "only-tried" |

  Scenario: What Kafka does not take is said beside the field it is about
    Given a PUT request to /_admin/apps/level-not-taken/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-not-taken/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | not-taken |
      | partitions | 3         |
      | copies     | 7         |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 422
    And the response payload property error.fields.copies matches ^There.cannot.be.this.many.copies:.*$ for 2nd ordered response

  Scenario: Whoever deletes a topic is told before who reads it
    Given a PUT request to /_admin/apps/level-who-reads/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-who-reads/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | read-by-some |
      | partitions | 1            |
      | copies     | 1            |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-who-reads/main/clusters/direct/groups/some-readers/offsets
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | new   | true         |
      | topic | read-by-some |
      | to    | latest       |
    And the 3rd ordered request is executed
    And a 4th ordered DELETE request to /level-who-reads/main/clusters/direct/topics/read-by-some?try=true
    When the 4th ordered request is executed
    Then the 4th ordered response status code is 200
    And the response payload properties for 4th ordered response are:
      | readBy[0].group | some-readers |
      | readBy[0].state | empty        |

  Scenario: A team's rule about its topics holds for everybody
    Given a PUT request to /_admin/apps/level-team-rule/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-team-rule/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | kept.accounts |
      | partitions | 1             |
      | copies     | 1             |
    And the 2nd ordered request is executed
    And a 3rd ordered DELETE request to /level-team-rule/main/clusters/direct/topics/kept.accounts
    And a 4th ordered GET request to /level-team-rule/main/clusters/direct/topics/kept.accounts
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 3rd ordered response status code is 403
    And the response payload properties for 3rd ordered response are:
      | error.message | Topics of the records team are emptied and deleted by the records team only |
    And the 4th ordered response status code is 200

  Scenario: Asking for a topic that is not there does not make it
    Given a PUT request to /_admin/apps/level-never-made/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered GET request to /level-never-made/main/clusters/direct/topics/never-made/messages
    And a 3rd ordered GET request to /level-never-made/main/clusters/direct/topics/never-made
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 404
    And the 3rd ordered response status code is 404
    And the response payload properties for 3rd ordered response are:
      | error.message | There is no topic "never-made" |
