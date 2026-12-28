Feature: How long people waited is known, and nobody had to write anything for it
  Whoever answers a request measures how long that took: the origin, or a machine of the
  operator's that answers by itself while it is cut off. It is kept by the component that
  answered, its version, the address as its manifest writes it, where it was answered and what is
  being rolled out, in steps of time that are the same everywhere. So "how many were answered
  within a second" is exact, and can be asked afterwards, with a limit nobody had thought of. What
  is promised to whom is the application's business: appd has no word for it.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |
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

  Scenario: How many were answered within a time is known, of what changes something and of what only looks
    Given a POST request to /_admin/apps/times-waited/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
      | name     | steps           |
    And the request is executed
    And a 2nd ordered POST request to /times-waited/main/steps
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | ms | 1500 |
    And a 3rd ordered GET request to /times-waited/main/steps
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the helper command is run with 'until /_admin/apps/times-waited/times times.main/steps.answered.total=2 --within 20'
    Then the helper command's output has the following properties:
      | times['main/steps'].answered.total                                   | 2         |
      | times['main/steps'].versions['1.0.0'].answered.total                 | 2         |
      | times['main/steps'].addresses['POST /steps'].answered.total          | 1         |
      | times['main/steps'].addresses['POST /steps'].answered.within['1000'] | 0         |
      | times['main/steps'].addresses['GET /steps'].answered.total           | 1         |
      | times['main/steps'].refused                                          | undefined |

  Scenario: What was refused has times of its own
    Given a POST request to /_admin/apps/times-refused/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
      | name     | steps           |
    And the request is executed
    And a 2nd ordered POST request to /times-refused/main/steps
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | ms     | 0    |
      | refuse | true |
    When the 2nd ordered request is executed
    And the helper command is run with 'until /_admin/apps/times-refused/times times.main/steps.refused.total=1 --within 20'
    Then the 2nd ordered response status code is 409
    And the helper command's output has the following properties:
      | times['main/steps'].refused.total | 1         |
      | times['main/steps'].answered      | undefined |

  Scenario: What broke was not answered in time, however fast it broke
    Given a POST request to /_admin/apps/times-broke/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
      | name     | steps           |
    And the request is executed
    And a 2nd ordered POST request to /times-broke/main/steps
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | ms    | 0    |
      | break | true |
    When the 2nd ordered request is executed
    And the helper command is run with 'until /_admin/apps/times-broke/times?within=30000 times.main/steps.failed.total=1 --within 20'
    Then the 2nd ordered response status code is 502
    And the helper command's output has the following properties:
      | times['main/steps'].failed.total | 1         |
      | times['main/steps'].answered     | undefined |

  Scenario: What was looked at is not kept, only the address as its component's manifest writes it
    Given a POST request to /_admin/apps/times-address/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | noticeboard@1.0.0 |
      | name     | board             |
    And the request is executed
    And a 2nd ordered GET request to /times-address/main/board/letters-to-robin
    And a 3rd ordered GET request to /times-address/main/board/letters-to-jules
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the helper command is run with 'until /_admin/apps/times-address/times times.main/board.answered.total=2 --within 20'
    Then the helper command's output has the following properties:
      | times['main/board'].addresses['GET /board/*'].answered.total                    | 2         |
      | times['main/board'].addresses['GET /board/letters-to-robin']                    | undefined |
      | times['main/board'].addresses['GET /times-address/main/board/letters-to-robin'] | undefined |

  Scenario: For a time between two steps appd says that it does not know, and does not guess
    Given a POST request to /_admin/apps/times-between/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
      | name     | steps           |
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/times-between/times?within=750
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 400
    And the response payload properties for 2nd ordered response are:
      | error.code    | NOT_A_STEP                                                                                                                                                              |
      | error.message | how many were answered within 750 ms is not known: times are kept in steps, and it is known for 10, 20, 50, 100, 200, 300, 500, 1000, 2000, 3000, 5000, 10000, 30000 ms |

  Scenario: What is sent twice was waited for once
    Given a POST request to /_admin/apps/times-twice/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
      | name     | steps           |
    And the request is executed
    And a 2nd ordered POST request to /times-twice/main/steps
    And the request header idempotency-key is 'times-twice-1' for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | ms | 0 |
    And a 3rd ordered POST request to /times-twice/main/steps
    And the request header idempotency-key is 'times-twice-1' for 3rd ordered request
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | ms | 0 |
    And a 4th ordered GET request to /times-twice/main/steps
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the helper command is run with 'until /_admin/apps/times-twice/times times.main/steps.answered.total=2 --within 20'
    Then the response header idempotency-replayed is '"true"' for 3rd ordered response
    And the helper command's output has the following properties:
      | times['main/steps'].addresses['POST /steps'].answered.total | 1 |
      | times['main/steps'].addresses['GET /steps'].answered.total  | 1 |

  @isolated
  Scenario: A change that is finished after its host died took as long as since it was first asked for
    Given the own-cloud command is run with "times-died"
    And a POST request to /_admin/apps/times-died/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
      | name     | steps           |
    And the request is executed
    When the outage command is run with 'interrupt acceptance/features/appd/times/interrupt-died.json --once /times-died/main/steps:first=1'
    And the helper command is run with 'until /_admin/apps/times-died/times times.main/steps.answered.total=1 --within 90'
    Then the helper command's output has the following properties:
      | times['main/steps'].answered.total           | 1 |
      | times['main/steps'].answered.within['10000'] | 0 |
    And the outage command's output has the following properties:
      | killed    | true |
      | restarted | true |

  Scenario: Each side of what another team is rolling out has times of its own
    Given the scene command is run with 'rollout.mjs watched times-sides'
    And a POST request to /times-sides/main/steps
    And the request header x-subject is 'jules'
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | ms | 0 |
    When the request is executed
    And the helper command is run with 'until /_admin/apps/times-sides/times times.main/steps.answered.total=2 --within 20'
    Then the helper command's output has the following properties:
      | times['main/steps'].answered.total                                                 | 2 |
      | times['main/steps'].arms['main/weather']['main/weather~next@1.0.0'].answered.total | 1 |

  Scenario: What is run every so often keeps nobody waiting, and is not measured
    Given a PUT request to /_admin/apps/times-nobody/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.beat.artifact | heartbeat@1.0.0 |
    And the request is executed
    And the helper command is run with 'until /_admin/apps/times-nobody/counts counts.main/beat.$answered.total>3'
    And a 2nd ordered GET request to /times-nobody/main/beats
    When the 2nd ordered request is executed
    And the helper command is run with 'until /_admin/apps/times-nobody/times times.main/beat.answered.total=1 --within 20'
    Then the helper command's output has the following properties:
      | times['main/beat'].answered.total                         | 1 |
      | times['main/beat'].addresses['GET /beats'].answered.total | 1 |

  Scenario: A machine that was cut off measured what it answered by itself, and hands that over when it is back
    When the scene command is run with 'rollout.mjs pulled times-alone'
    And the helper command is run with 'until /_admin/apps/times-alone/times times.main/steps.places.nodes.answered.total=3 --within 40'
    Then the helper command's output has the following properties:
      | times['main/steps'].places.nodes.answered.total             | 3 |
      | times['main/steps'].addresses['POST /steps'].answered.total | 3 |

  Scenario: What was done with no connection was answered there and then, and how late it arrived is kept beside that
    When the scene command is run with 'rollout.mjs pulled times-late'
    And the helper command is run with 'until /_admin/apps/times-late/times times.main/steps.answered.total=5 times.main/steps.late.total=3 --within 40'
    Then the helper command's output has the following properties:
      | times['main/steps'].answered.total                                             | 5 |
      | times['main/steps'].late.total                                                 | 3 |
      | times['main/steps'].late.within['900000']                                      | 3 |
      | times['main/steps'].arms['main/weather']['main/weather~next@1.0.0'].late.total | 2 |

  Scenario: Somebody's own device is not asked how long its answers took
    Given a PUT request to /_admin/apps/times-own/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact | roaming-board@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/times-own-phone on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | times-own       |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/times-own-phone/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/times-own-phone/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered GET request to /@times-own-phone/times-own/main/board/one on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered GET request to /@times-own-phone/times-own/main/board/two on edge
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /_edge/nodes/times-own-phone/link on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload properties for 6th ordered request on edge are:
      | up | true |
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /_edge/nodes/times-own-phone/sync on edge
    And the 7th ordered request is executed on edge
    And a 8th ordered GET request to /@times-own-phone/times-own/main/board/three on edge
    When the 8th ordered request is executed on edge
    And the helper command is run with 'until /_admin/apps/times-own/times times.main/board.answered.total=1 --within 20'
    Then the response header x-appd-offline is '"true"' for 4th ordered response on edge
    And the response header x-appd-offline is '"true"' for 5th ordered response on edge
    And the 8th ordered response status code is 200 on edge
    And the response header x-appd-offline is missing for 8th ordered response on edge
    And the helper command's output has the following properties:
      | times['main/board'].answered.total | 1         |
      | times['main/board'].places.nodes   | undefined |

  Scenario: What a machine hands over twice, because it did not hear that it was taken, is added once
    Given a PUT request to /_admin/apps/times-handed/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.steps.artifact | two-steps@1.0.0 |
    And the request is executed
    And the appd command is run with 'enrol times-handed times-handed-machine --key D+w6PPTgyi4Q+zW11goz5/oNYSk6QEQQaUKPZrY7Gng= --scopes main'
    And the machine command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the next command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the machine command is run with 'tell /times-handed/_edge/times --key acceptance/keys/stranger.json --body @acceptance/features/appd/times/handed.json'
    When the machine command is run with 'tell /times-handed/_edge/times --key acceptance/keys/stranger.json --body @acceptance/features/appd/times/handed.json'
    And the next command is run with 'tell /times-handed/_edge/times --key acceptance/keys/stranger.json --body @acceptance/features/appd/times/handed-next.json'
    And the helper command is run with 'until /_admin/apps/times-handed/times times.main/steps.answered.total=2 --within 20'
    Then the machine command's output has the following properties:
      | status | 200 |
    And the next command's output has the following properties:
      | status | 200 |
    And the helper command's output has the following properties:
      | times['main/steps'].places.nodes.answered.total | 2 |

  Scenario: A machine is believed about what it answered itself, in the scopes it was enrolled for, and no more
    Given a PUT request to /_admin/apps/times-beyond/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.steps.artifact | two-steps@1.0.0 |
    And the request is executed
    And the appd command is run with 'enrol times-beyond times-beyond-machine --key D+w6PPTgyi4Q+zW11goz5/oNYSk6QEQQaUKPZrY7Gng= --scopes main'
    And the machine command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    When the machine command is run with 'tell /times-beyond/_edge/times --key acceptance/keys/stranger.json --body @acceptance/features/appd/times/handed-beyond.json'
    And the helper command is run with 'until /_admin/apps/times-beyond/times times.main/steps.answered.total=1 --within 20'
    Then the helper command's output has the following properties:
      | times['main/steps'].places.nodes.answered.total | 1         |
      | times['main/steps'].places.east                 | undefined |
      | times['other/steps']                            | undefined |

  Scenario: What a machine measured that nobody enrolled is not taken
    Given a PUT request to /_admin/apps/times-stranger/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.steps.artifact | two-steps@1.0.0 |
    And the request is executed
    And the machine command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    When the machine command is run with 'tell /times-stranger/_edge/times --key acceptance/keys/stranger.json --body @acceptance/features/appd/times/handed.json'
    And the appd command is run with 'times times-stranger'
    Then the machine command's output has the following properties:
      | status          | 403          |
      | body.error.code | NOT_ENROLLED |
    And the appd command's output has the following properties:
      | times['main/steps'] | undefined |

  @asvs:8.2.2
  Scenario: A component of another application sees the times of what it may look at, and not even that they differ by anything else
    Given the scene command is run with 'rollout.mjs watched times-seen --look main/steps'
    And the helper command is run with 'until /_admin/apps/times-seen/times times.main/steps.answered.total=1 --within 20'
    And a POST request to /times-seen-mission/main/ask
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | system       | watched |
      | path         | /look   |
      | body.minutes | 60      |
      | body.within  | 30000   |
    When the request is executed
    Then the response status code is 201
    And the response payload properties are:
      | times['main/steps'].answered.total       | 1         |
      | times['main/steps'].arms['main/weather'] | undefined |
      | times['main/weather']                    | undefined |
