Feature: A component names what must be true, and another component says whether it is
  A component may name a condition that must hold each time it is used. The name is the
  application's own, and one of its components answers it, yes or no: it is handed the session
  and the device that ask, and may look at anything else it likes. appd asks before the
  component runs, so the component checks nothing itself, and it knows nothing of what the
  condition is about: people, devices, or the tide. Where nobody answers, or the answer fails,
  that is a no. An application may add a condition of its own to a component, and cannot take
  away one the component's team has set.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  @asvs:8.2.1
  Scenario: A component is used by whoever its condition holds for
    Given a PUT request to /_admin/apps/holds-yes/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.house-device.artifact  | registered-device@1.0.0 |
      | scopes.main.components.may-count.artifact     | doorkeeper@1.0.0        |
      | scopes.main.components.may-count.config.allow | ["robin"]               |
      | scopes.main.components.steps.artifact         | guarded-steps@1.0.0     |
    And the request is executed
    And a 2nd ordered POST request to /holds-yes/main/steps
    And the request header x-subject is "robin" for 2nd ordered request
    And a 3rd ordered GET request to /holds-yes/main/steps
    And the request header x-subject is "robin" for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response payload properties for 3rd ordered response are:
      | first  | 1 |
      | second | 1 |

  @asvs:8.2.1
  Scenario: Someone the condition does not hold for is refused, and is not told why
    Given a PUT request to /_admin/apps/holds-no/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.house-device.artifact  | registered-device@1.0.0 |
      | scopes.main.components.may-count.artifact     | doorkeeper@1.0.0        |
      | scopes.main.components.may-count.config.allow | ["robin"]               |
      | scopes.main.components.steps.artifact         | guarded-steps@1.0.0     |
    And the request is executed
    And a 2nd ordered POST request to /holds-no/main/steps
    And the request header x-subject is "kim" for 2nd ordered request
    And a 3rd ordered GET request to /holds-no/main/steps
    And the request header x-subject is "robin" for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 403
    And the response payload properties for 2nd ordered response are:
      | error.code    | NOT_ALLOWED                                      |
      | error.message | this is not for whoever is asking, as things are |
    And the response payload properties for 3rd ordered response are:
      | first | 0 |

  Scenario: A condition nobody answers does not hold
    Given a PUT request to /_admin/apps/holds-nobody/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.house-device.artifact | registered-device@1.0.0 |
      | scopes.main.components.steps.artifact        | guarded-steps@1.0.0     |
    And a 2nd ordered POST request to /holds-nobody/main/steps
    And the request header x-subject is "robin" for 2nd ordered request
    When the request is executed
    And the 2nd ordered request is executed
    Then the response payload properties are:
      | components.main/steps | pending |
    And the 2nd ordered response status code is 404

  Scenario: A condition whose answer fails does not hold
    Given a PUT request to /_admin/apps/holds-fails/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.house-device.artifact  | registered-device@1.0.0 |
      | scopes.main.components.may-count.artifact     | doorkeeper@1.0.0        |
      | scopes.main.components.may-count.config.fails | true                    |
      | scopes.main.components.may-count.config.allow | ["robin"]               |
      | scopes.main.components.steps.artifact         | guarded-steps@1.0.0     |
    And the request is executed
    And a 2nd ordered POST request to /holds-fails/main/steps
    And the request header x-subject is "robin" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 403
    And the response payload property error.code is "NOT_ALLOWED" for 2nd ordered response

  Scenario: An application adds a condition of its own, about something appd has never heard of
    Given a PUT request to /_admin/apps/holds-tide/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.high-tide.artifact | doorkeeper@1.0.0    |
      | scopes.main.components.board.artifact     | roaming-board@1.0.0 |
      | scopes.main.components.board.when         | ["high-tide"]       |
    And the request is executed
    And a 2nd ordered GET request to /holds-tide/main/board/about
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /holds-tide/main/high-tide
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | on | true |
    When the 3rd ordered request is executed
    And the helper command is run with 'until /holds-tide/main/board/about error=undefined --within 10'
    Then the 2nd ordered response status code is 403
    And the helper command's output has the following properties:
      | about | a board anyone pins to |

  Scenario: An application cannot take away a condition the component's team has set
    Given a PUT request to /_admin/apps/holds-kept/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.house-device.artifact  | registered-device@1.0.0 |
      | scopes.main.components.may-count.artifact     | doorkeeper@1.0.0        |
      | scopes.main.components.may-count.config.allow | ["robin"]               |
      | scopes.main.components.steps.artifact         | guarded-steps@1.0.0     |
      | scopes.main.components.steps.embed            | true                    |
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/holds-kept/embeds
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | own.holds.parts.main.steps.when       | ["may-count"]                                  |
      | own.holds.parts.main.steps.embed.when | ["house-device"]                               |
      | own.holds.parts.main.steps.here       | false                                          |
      | own.holds.parts.main.steps.why        | it is embedded only where "house-device" holds |

  Scenario: A condition that could only be answered while it holds is refused
    Given a PUT request to /_admin/apps/holds-circle/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.high-tide.artifact | doorkeeper@1.0.0 |
      | scopes.main.components.high-tide.when     | ["high-tide"]    |
    When the request is executed
    Then the response status code is 400
    And the response payload property error.code is "CONDITION_CYCLE"

  Scenario: Whoever applies a composition hears what will be missing on a device, before one is cut off
    Given a PUT request to /_admin/apps/holds-warns/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.house-device.artifact | registered-device@1.0.0 |
      | scopes.main.components.board.artifact        | noticeboard@1.0.0       |
      | scopes.main.components.weather.artifact      | roaming-pinner@1.0.0    |
    When the request is executed
    Then the response status code is 200
    And the response payload properties are:
      | warnings[0] | main/weather may be on a device, and while that is offline it goes without "board" (main/board stays at the origin) |
      | warnings[1] | undefined                                                                                                           |

  Scenario: Whoever applies a composition hears whom a component on a device will not be able to ask
    Given a PUT request to /_admin/apps/holds-unasked/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact    | roaming-board@1.0.0                                                        |
      | scopes.main.components.forecast.artifact | pinner@1.0.0                                                               |
      | scopes.main.components.forecast.config   | {"pin": [{"operation": "note", "id": "today", "says": "Rain by evening"}]} |
    When the request is executed
    Then the response status code is 200
    And the response payload properties are:
      | warnings[0] | main/board may be on a device, and while that is offline it cannot ask main/forecast (note): let that go there as well ("embed": true), or keep main/board at the origin (embed: false) |
      | warnings[1] | undefined                                                                                                                                                                               |
