Feature: What an application counts can be relied on
  A component says in its manifest what it counts, and says when it happens. appd keeps the
  number with the news that the request is over: whatever a request goes through, it is counted
  once, and not at all if it came to nothing. And each count knows which version of every
  component that is being rolled out the person had. What counts is seldom what was changed: a
  worse version of one component shows in the numbers of another, whose team changed nothing.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the outage command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |
    And the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 2m                |

  Scenario: What is sent twice is counted once
    Given a POST request to /_admin/apps/counts-twice/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
      | name     | steps           |
    And the request is executed
    And a 2nd ordered POST request to /counts-twice/main/steps
    And the request header idempotency-key is 'counts-twice-1' for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | ms | 0 |
    And a 3rd ordered POST request to /counts-twice/main/steps
    And the request header idempotency-key is 'counts-twice-1' for 3rd ordered request
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | ms | 0 |
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the helper command is run with 'until /_admin/apps/counts-twice/counts counts.main/steps.taken.total=1 --within 20'
    Then the 3rd ordered response status code is 201
    And the response header idempotency-replayed is '"true"' for 3rd ordered response
    And the helper command's output has the following properties:
      | says['main/steps'].taken                     | Both steps taken |
      | counts['main/steps'].taken.total             | 1                |
      | counts['main/steps'].taken.versions['1.0.0'] | 1                |
      | counts['main/steps'].$answered.total         | 1                |

  Scenario: What came to nothing is not counted, and that it was refused is
    Given a POST request to /_admin/apps/counts-refused/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
      | name     | steps           |
    And the request is executed
    And a 2nd ordered POST request to /counts-refused/main/steps
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | ms     | 0    |
      | refuse | true |
    When the 2nd ordered request is executed
    And the helper command is run with 'until /_admin/apps/counts-refused/counts counts.main/steps.$refused.total=1 --within 20'
    Then the 2nd ordered response status code is 409
    And the helper command's output has the following properties:
      | counts['main/steps'].$refused.total | 1         |
      | counts['main/steps'].taken          | undefined |
      | counts['main/steps'].$answered      | undefined |

  @isolated
  Scenario: What is finished after its host died is counted once
    Given the own-cloud command is run with "counts-died"
    And a POST request to /_admin/apps/counts-died/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
      | name     | steps           |
    And the request is executed
    When the outage command is run with 'interrupt acceptance/features/appd/counts/interrupt-died.json --once /counts-died/main/steps:first=1'
    And the helper command is run with 'until /counts-died/main/steps second=1 --within 60'
    And the helper command is run with 'until /_admin/apps/counts-died/counts counts.main/steps.taken.total=1 --within 20'
    Then the helper command's output has the following properties:
      | counts['main/steps'].taken.total     | 1 |
      | counts['main/steps'].$answered.total | 1 |
    And the outage command's output has the following properties:
      | killed    | true |
      | restarted | true |

  Scenario: A count falls on the side of what another team is rolling out
    Given a PUT request to /_admin/apps/counts-sides/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact     | noticeboard@1.0.0 |
      | scopes.main.components.weather.artifact   | pinner@1.0.0      |
      | scopes.main.components.weather.config.pin | []                |
      | scopes.main.components.steps.artifact     | two-steps@1.0.0   |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/counts-sides/scopes/main/components/weather/variants/next
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact          | pinner@1.0.0 |
      | config.pin        | []           |
      | audience.subjects | ["robin"]    |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /counts-sides/main/steps
    And the request header x-subject is 'robin' for 3rd ordered request
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | ms | 0 |
    And a 4th ordered POST request to /counts-sides/main/steps
    And the request header x-subject is 'jules' for 4th ordered request
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | ms | 0 |
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the helper command is run with 'until /_admin/apps/counts-sides/counts counts.main/steps.taken.total=2 --within 20'
    Then the helper command's output has the following properties:
      | counts['main/steps'].taken.total                                           | 2 |
      | counts['main/steps'].taken.arms['main/weather']['main/weather~next@1.0.0'] | 1 |
      | counts['main/steps'].taken.arms['main/weather']['main/weather@1.0.0']      | 1 |

  Scenario: What was done with no connection is counted for the version it was done with, though that is gone
    When the scene command is run with 'rollout.mjs pulled counts-late'
    And the helper command is run with 'until /_admin/apps/counts-late/counts counts.main/steps.taken.total=3 --within 40'
    Then the helper command's output has the following properties:
      | counts['main/steps'].taken.total                                           | 3 |
      | counts['main/steps'].taken.arms['main/weather']['main/weather~next@1.0.0'] | 2 |
      | counts['main/steps'].taken.arms['main/weather']['main/weather@1.0.0']      | 1 |
