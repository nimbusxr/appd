Feature: Somebody makes sure that it happened
  The assurance team does none of the work. It asks each team what they promised and by when, sees
  what did not happen, and keeps it open under somebody's name until they say what was done. It has
  a part of what did happen looked at once more before it leaves.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the floor command with the following properties:
      | command | mise exec -- node floor.mjs |
      | dir     | scenes                      |
      | timeout | 3m                          |

  Scenario: What should have been done by now is listed, with whose it is to do
    Given the floor command is run with 'open dc-late --goods coffee'
    And a GET request to /dc-late/reno/issues
    And the request header authorization is 'Bearer key-dc-6180'
    When the floor command is run with 'ship dc-late S-1 coffee=5 --in 50'
    And the request is executed
    Then the response payload properties are:
      | issues[0].what  | Pick 5 × Ground Coffee for S-1 |
      | issues[0].team  | Floor                          |
      | issues[0].owner | null                           |
      | issues[1]       | undefined                      |

  Scenario: What came late stays open until somebody says what they did about it
    Given the floor command is run with 'open dc-open --goods coffee'
    And the floor command is run with 'ship dc-open S-1 coffee=5 --in 50'
    And the floor command is run with 'issue dc-open sam take'
    And the floor command is run with 'work dc-open devon'
    And a GET request to /dc-open/reno/issues
    And the request header authorization is 'Bearer key-dc-6180'
    And the request is executed
    And a 2nd ordered GET request to /dc-open/reno/issues
    And the request header authorization is 'Bearer key-dc-6180' for 2nd ordered request
    When the floor command is run with 'issue dc-open sam close The store expects it at five'
    And the 2nd ordered request is executed
    Then the response payload properties are:
      | issues[0].over  | true                   |
      | issues[0].owner | staff_71c0a5e39b26f84d |
    And the response payload properties for 2nd ordered response are:
      | issues[0] | undefined |

  Scenario: An issue is not closed without a word about it
    Given the floor command is run with 'open dc-word --goods coffee'
    And the floor command is run with 'ship dc-word S-1 coffee=5 --in 50'
    And a GET request to /dc-word/reno/issues
    And the request header authorization is 'Bearer key-dc-6180'
    When the floor command is run with 'issue dc-word sam close'
    And the request is executed
    Then the floor command's output has the following properties:
      | status | 422                        |
      | said   | say what was done about it |
    And the response payload properties are:
      | issues[0].team | Floor |

  Scenario: Of somebody whose handheld has no signal it says when they were last heard from
    Given the floor command is run with 'open dc-silent --goods coffee --handhelds devon'
    And the floor command is run with 'ship dc-silent S-1 coffee=5 --in 60.1'
    And a POST request to /dc-silent/reno/work/next
    And the request header authorization is 'Bearer key-dc-2718'
    And the request is executed
    And the floor command is run with 'signal dc-silent devon --off'
    And a 2nd ordered GET request to /dc-silent/reno/office
    And the request header authorization is 'Bearer key-dc-6180' for 2nd ordered request
    When the floor command is run with 'issue dc-silent sam take'
    And the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | panels[0].blocks[0].items[0].title | Pick 5 × Ground Coffee for S-1 |
    And the response payload properties for 2nd ordered response match:
      | panels[0].blocks[0].items[0].note | .*Last heard from Devon Park.* |
