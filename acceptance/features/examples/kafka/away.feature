@kafka
Feature: While Kafka is slow or away, what is known is shown, and it is said what is not
  That is when people most want to look. Nobody waits longer than ten seconds, nothing that is missing passes for all
  there is, and whoever changes something is told whether it was done.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the ways fault proxy with the following properties:
      | url | ${sys:kafka.ways} |

  Scenario: A Kafka that is slow is waited for
    Given a PUT request to /_admin/apps/level-slow/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-slow/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | waited-for |
      | partitions | 2          |
      | copies     | 1          |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-slow/main/clusters/direct/topics/waited-for/messages
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | messages              | [{}, {}] |
      | messages[0].partition | 0        |
      | messages[0].value     | first    |
      | messages[1].partition | 1        |
      | messages[1].value     | second   |
    And the 3rd ordered request is executed
    And the slow-1 connection is slowed by 700ms
    And the slow-2 connection is slowed by 700ms
    And a 4th ordered GET request to /level-slow/main/clusters/slow/topics/waited-for/messages
    When the 4th ordered request is executed
    Then the 4th ordered response status code is 200
    And the response payload properties for 4th ordered response are:
      | messages.length() | 2 |
      | missing.length()  | 0 |

  Scenario: An answer that is cut off in the middle is not taken for a whole one
    Given a PUT request to /_admin/apps/level-torn/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-torn/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | torn |
      | partitions | 1    |
      | copies     | 1    |
    And the 2nd ordered request is executed
    And the torn-1 connection closes after 100 bytes
    And the torn-2 connection closes after 100 bytes
    And a 3rd ordered GET request to /level-torn/main/clusters/torn/topics
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 502
    And the response payload property error.message matches ^.*,.in.the.middle.of.an.answer$ for 3rd ordered response

  Scenario: Whoever asks while a broker says nothing is answered within ten seconds, with what the others have
    Given a PUT request to /_admin/apps/level-hangs/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-hangs/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | one-hangs |
      | partitions | 2         |
      | copies     | 1         |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-hangs/main/clusters/direct/topics/one-hangs/messages
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | messages              | [{}, {}] |
      | messages[0].partition | 0        |
      | messages[0].value     | first    |
      | messages[1].partition | 1        |
      | messages[1].value     | second   |
    And the 3rd ordered request is executed
    And the hangs-2 connection hangs
    And a 4th ordered GET request to /level-hangs/main/clusters/hangs/topics/one-hangs/messages
    When the 4th ordered request is executed
    And the helper command is run with 'until /_admin/apps/level-hangs/times times.main/messages.answered.total>1 --within 30'
    Then the 4th ordered response status code is 200
    And the response payload properties for 4th ordered response are:
      | messages.length() | 1 |
      | missing.length()  | 1 |
    And the response payload property missing[0].why matches ^.*nothing.came.for.8.seconds.*$ for 4th ordered response
    And the helper command's output has the following properties:
      | times['main/messages'].addresses['GET /clusters/:cluster/topics/:topic/messages'].answered.within['10000'] | 1 |

  Scenario: While a broker is gone the messages of the others are shown, and it is said which are missing
    Given a PUT request to /_admin/apps/level-gone/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-gone/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | one-gone |
      | partitions | 2        |
      | copies     | 1        |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-gone/main/clusters/direct/topics/one-gone/messages
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | messages              | [{}, {}] |
      | messages[0].partition | 0        |
      | messages[0].value     | first    |
      | messages[1].partition | 1        |
      | messages[1].value     | second   |
    And the 3rd ordered request is executed
    And the gone-2 connection is cut off
    And a 4th ordered GET request to /level-gone/main/clusters/gone/topics/one-gone/messages
    When the 4th ordered request is executed
    Then the 4th ordered response status code is 200
    And the response payload properties for 4th ordered response are:
      | messages.length() | 1 |
      | missing.length()  | 1 |
    And the response payload property missing[0].why matches ^"gone".(does.not.answer|ended.the.connection).at.kafka.localhost:19314.*$ for 4th ordered response

  Scenario: Once a broker is back, everything is there again
    Given a PUT request to /_admin/apps/level-back/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-back/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | one-back |
      | partitions | 2        |
      | copies     | 1        |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-back/main/clusters/direct/topics/one-back/messages
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | messages              | [{}, {}] |
      | messages[0].partition | 0        |
      | messages[0].value     | first    |
      | messages[1].partition | 1        |
      | messages[1].value     | second   |
    And the 3rd ordered request is executed
    And the back-2 connection is cut off
    And a 4th ordered GET request to /level-back/main/clusters/back/topics/one-back/messages
    And the 4th ordered request is executed
    And a 5th ordered GET request to /level-back/main/clusters/back/topics/one-back/messages
    When the back-2 connection is restored
    And the 5th ordered request is executed
    Then the 5th ordered response status code is 200
    And the response payload properties for 5th ordered response are:
      | messages.length() | 2 |
      | missing.length()  | 0 |

  Scenario: Whoever is told that nobody knows whether all of it was done can look it up, and nothing is there twice
    Given a PUT request to /_admin/apps/level-half/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-half/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | in-part |
      | partitions | 2       |
      | copies     | 1       |
    And the 2nd ordered request is executed
    And the half-2 connection hangs
    And a 3rd ordered POST request to /level-half/main/clusters/half/topics/in-part/messages
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | messages              | [{}, {}] |
      | messages[0].partition | 0        |
      | messages[0].value     | first    |
      | messages[1].partition | 1        |
      | messages[1].value     | second   |
    And a 4th ordered GET request to /level-half/main/clusters/half/changes?on=in-part&limit=1
    And a 5th ordered GET request to /level-half/main/clusters/direct/topics/in-part/messages
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 3rd ordered response status code is 504
    And the response payload property error.message matches ^A.part.of.this.was.done..Nobody.knows.whether.the.rest.was.*$ for 3rd ordered response
    And the response payload properties for 4th ordered response are:
      | changes[0].outcome | begun |
    And the response payload properties for 5th ordered response are:
      | messages.length() | 2 |

  @waits
  Scenario: What was seen last is shown while nobody can ask Kafka, with when that was
    Given a PUT request to /_admin/apps/level-seen/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And the helper command is run with 'until /level-seen/main/clusters/seen/attention at>0 --within 90'
    And the seen-1 connection is cut off
    And the seen-2 connection is cut off
    And a 2nd ordered GET request to /level-seen/main/clusters/seen
    When the 2nd ordered request is executed
    And the helper command is run with 'until /level-seen/main/clusters/seen/attention at>0 --within 5'
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | reachable | false |
    And the response payload property why matches ^"seen".(does.not.answer|ended.the.connection).at.kafka.localhost:19307.*$ for 2nd ordered response
    And the helper command's exit code is 0
