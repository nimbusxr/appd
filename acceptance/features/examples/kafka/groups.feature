@kafka
Feature: A group reads again, or goes on elsewhere, and can be put back
  Where a group goes on can be changed while nobody is in it. Whoever does it is told how many messages it reads once
  more and how many never, and can put it back to where it was.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  Scenario: Whoever has a group read again is told how many messages come once more
    Given a PUT request to /_admin/apps/level-again/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-again/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | again |
      | partitions | 1     |
      | copies     | 1     |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-again/main/clusters/direct/topics/again/messages
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | messages          | [{}, {}, {}] |
      | messages[0].value | first        |
      | messages[1].value | second       |
      | messages[2].value | third        |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /level-again/main/clusters/direct/groups/again-readers/offsets
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | new   | true   |
      | topic | again  |
      | to    | latest |
    And the 4th ordered request is executed
    And a 5th ordered POST request to /level-again/main/clusters/direct/groups/again-readers/offsets
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | topic | again    |
      | to    | earliest |
      | try   | true     |
    And a 6th ordered GET request to /level-again/main/clusters/direct/groups/again-readers
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    Then the 5th ordered response status code is 200
    And the response payload properties for 5th ordered response are:
      | again   | 3 |
      | skipped | 0 |
    And the response payload properties for 6th ordered response are:
      | lag | 0 |

  Scenario: A group that was moved is put back to where it was
    Given a PUT request to /_admin/apps/level-put-back/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-put-back/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | put-back |
      | partitions | 1        |
      | copies     | 1        |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-put-back/main/clusters/direct/topics/put-back/messages
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | messages          | [{}, {}] |
      | messages[0].value | first    |
      | messages[1].value | second   |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /level-put-back/main/clusters/direct/groups/moved-readers/offsets
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | new   | true     |
      | topic | put-back |
      | to    | earliest |
    And the 4th ordered request is executed
    When the helper command is run with 'send acceptance/features/examples/kafka/put-back.json'
    Then the helper command's output has the following properties:
      | moved.body.skipped | 2   |
      | moved.status       | 200 |
      | back.status        | 200 |
      | now.body.lag       | 2   |
