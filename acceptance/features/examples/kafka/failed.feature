@kafka
Feature: Messages that failed are put together by their reason, corrected and sent back
  A program that cannot handle a message puts it into a topic of its own, with why. Somebody has to find out what
  is wrong with them, and what was wrong once was mostly wrong with many.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: Those that failed for the same reason are one, with what they have in common
    Given a PUT request to /_admin/apps/level-reasons/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-reasons/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | reasons |
      | partitions | 1       |
      | copies     | 1       |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-reasons/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | name       | reasons.dlt |
      | partitions | 1           |
      | copies     | 1           |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /level-reasons/main/clusters/direct/topics/reasons.dlt/messages
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | messages                     | [{ "headers": [{}, {}] }, { "headers": [{}, {}] }] |
      | messages[0].key              | loan-1                                             |
      | messages[0].value            | "{"loan":1,"days":0}"                              |
      | messages[0].headers[0].name  | error                                              |
      | messages[0].headers[0].value | loan 1 has no days                                 |
      | messages[0].headers[1].name  | original-topic                                     |
      | messages[0].headers[1].value | reasons                                            |
      | messages[1].key              | loan-2                                             |
      | messages[1].value            | "{"loan":2,"days":0}"                              |
      | messages[1].headers[0].name  | error                                              |
      | messages[1].headers[0].value | loan 2 has no days                                 |
      | messages[1].headers[1].name  | original-topic                                     |
      | messages[1].headers[1].value | reasons                                            |
    And the 4th ordered request is executed
    And a 5th ordered GET request to /level-reasons/main/clusters/direct/failed/reasons.dlt
    When the 5th ordered request is executed
    Then the 5th ordered response status code is 200
    And the response payload properties for 5th ordered response are:
      | reasons.length()      | 1                  |
      | reasons[0].why        | loan … has no days |
      | reasons[0].topic      | reasons            |
      | reasons[0].open       | 2                  |
      | reasons[0].alike.days | 0                  |

  Scenario: They are sent back corrected, each of them once
    Given a PUT request to /_admin/apps/level-corrected/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-corrected/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | corrected |
      | partitions | 1         |
      | copies     | 1         |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-corrected/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | name       | corrected.dlt |
      | partitions | 1             |
      | copies     | 1             |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /level-corrected/main/clusters/direct/topics/corrected.dlt/messages
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | messages                     | [{ "headers": [{}, {}] }, { "headers": [{}, {}] }] |
      | messages[0].key              | loan-1                                             |
      | messages[0].value            | "{"loan":1,"days":0}"                              |
      | messages[0].headers[0].name  | error                                              |
      | messages[0].headers[0].value | loan 1 has no days                                 |
      | messages[0].headers[1].name  | original-topic                                     |
      | messages[0].headers[1].value | corrected                                          |
      | messages[1].key              | loan-2                                             |
      | messages[1].value            | "{"loan":2,"days":0}"                              |
      | messages[1].headers[0].name  | error                                              |
      | messages[1].headers[0].value | loan 2 has no days                                 |
      | messages[1].headers[1].name  | original-topic                                     |
      | messages[1].headers[1].value | corrected                                          |
    And the 4th ordered request is executed
    And a 5th ordered POST request to /level-corrected/main/clusters/direct/failed/corrected.dlt/201184ae251ece00/send
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | set.days | 14 |
    And a 6th ordered POST request to /level-corrected/main/clusters/direct/failed/corrected.dlt/201184ae251ece00/send
    And a request payload using an application/json empty content template for 6th ordered request
    And the request payload properties for 6th ordered request are:
      | set.days | 14 |
    And a 7th ordered GET request to /level-corrected/main/clusters/direct/topics/corrected/messages
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    Then the 5th ordered response status code is 200
    And the 6th ordered response status code is 409
    And the response payload properties for 7th ordered response are:
      | messages.length()      | 2                      |
      | messages[0].value.text | "{"loan":2,"days":14}" |
      | messages[1].value.text | "{"loan":1,"days":14}" |

  Scenario: Some are left alone, and it is said why
    Given a PUT request to /_admin/apps/level-left/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-left/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | left |
      | partitions | 1    |
      | copies     | 1    |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-left/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | name       | left.dlt |
      | partitions | 1        |
      | copies     | 1        |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /level-left/main/clusters/direct/topics/left.dlt/messages
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | messages                     | [{ "headers": [{}, {}] }, { "headers": [{}, {}] }] |
      | messages[0].key              | loan-1                                             |
      | messages[0].value            | "{"loan":1,"days":0}"                              |
      | messages[0].headers[0].name  | error                                              |
      | messages[0].headers[0].value | loan 1 has no days                                 |
      | messages[0].headers[1].name  | original-topic                                     |
      | messages[0].headers[1].value | left                                               |
      | messages[1].key              | loan-2                                             |
      | messages[1].value            | "{"loan":2,"days":0}"                              |
      | messages[1].headers[0].name  | error                                              |
      | messages[1].headers[0].value | loan 2 has no days                                 |
      | messages[1].headers[1].name  | original-topic                                     |
      | messages[1].headers[1].value | left                                               |
    And the 4th ordered request is executed
    And a 5th ordered POST request to /level-left/main/clusters/direct/failed/left.dlt/669253572587dabe/leave
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | because | The books are back already |
    And a 6th ordered GET request to /level-left/main/clusters/direct/failed/left.dlt
    And a 7th ordered GET request to /level-left/main/clusters/direct/changes?on=left.dlt&limit=1
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    Then the 5th ordered response status code is 200
    And the response payload properties for 6th ordered response are:
      | reasons[0].open | 0 |
      | reasons[0].left | 2 |
    And the response payload properties for 7th ordered response are:
      | changes[0].what    | failed.leave               |
      | changes[0].because | The books are back already |
