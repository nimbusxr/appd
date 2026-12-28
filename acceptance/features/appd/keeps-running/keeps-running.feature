Feature: A release stops nothing that runs
  Every component says in its manifest what it requires of others, and in which versions. A release after which a
  component that runs now would no longer have that is refused before anything changes, with the names of those that would
  stop and what each of them would lack. It makes no difference whether the release goes forward or back. Where it is to be
  done all the same, whoever does it names each component that may stop. Whoever takes a component out has said so by that.
  A noticeboard is offered in version 1 by noticeboard@1.0.0, and in version 2 by noticeboard@2.0.0. pinner@1.0.0 pins its
  notes to a board in version 1, and pinner@2.0.0 to one in version 2.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |
    And the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 3m                |

  Scenario: A version that no longer offers what another component requires is refused, and nothing changes
    Given a PUT request to /_admin/apps/keeps-offered/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact     | noticeboard@1.0.0                                           |
      | scopes.main.components.weather.artifact   | pinner@1.0.0                                                |
      | scopes.main.components.weather.config.pin | [{"operation":"note","id":"forecast","data":{"page":null}}] |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/keeps-offered/scopes/main/components/board
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property artifact is "noticeboard@2.0.0" for 2nd ordered request
    And a 3rd ordered GET request to /_admin/apps/keeps-offered/structure
    And a 4th ordered GET request to /keeps-offered/main/board
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 2nd ordered response status code is 409
    And the response payload properties for 2nd ordered response are:
      | error.code         | WOULD_STOP                                                                                                                                                                                                                  |
      | error.message      | weather in scope "main" would stop: pinner@1.0.0 requires "board" ^1.0.0, and noticeboard@2.0.0 provides 2.0.0. Nothing was changed. To do it all the same, and have it wait until what is missing is there: --stop weather |
      | error.detail.stops | ["main/weather"]                                                                                                                                                                                                            |
    And the response payload properties for 3rd ordered response are:
      | structure.components['main/board'].artifact | noticeboard@1.0.0 |
      | structure.components['main/weather'].status | active            |
    And the response payload properties for 4th ordered response are:
      | notes | ["forecast"] |

  Scenario: Released together with what goes with it, the same version is taken
    Given a PUT request to /_admin/apps/keeps-together/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact   | noticeboard@1.0.0 |
      | scopes.main.components.weather.artifact | pinner@1.0.0      |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/keeps-together/composition
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | scopes.main.components.board.artifact   | noticeboard@2.0.0 |
      | scopes.main.components.weather.artifact | pinner@2.0.0      |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | components['main/board']   | active |
      | components['main/weather'] | active |

  Scenario: A new version that would wait itself does not take the place of one that runs
    Given a PUT request to /_admin/apps/keeps-itself/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact   | noticeboard@1.0.0 |
      | scopes.main.components.weather.artifact | pinner@1.0.0      |
    And the request is executed
    And a 2nd ordered PATCH request to /_admin/apps/keeps-itself/scopes/main/components/weather
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property artifact is "pinner@2.0.0" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 409
    And the response payload properties for 2nd ordered response are:
      | error.detail.why | ["weather in scope \"main\" would stop: pinner@2.0.0 requires \"board\" ^2.0.0, and noticeboard@1.0.0 provides 1.0.0."] |

  Scenario: A composition that leaves out what a component in it requires is refused whole
    Given a PUT request to /_admin/apps/keeps-left-out/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact   | noticeboard@1.0.0 |
      | scopes.main.components.weather.artifact | pinner@1.0.0      |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/keeps-left-out/composition
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | scopes.main.components.weather.artifact | pinner@1.0.0    |
      | scopes.main.components.steps.artifact   | two-steps@1.0.0 |
    And a 3rd ordered GET request to /_admin/apps/keeps-left-out/structure
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 409
    And the response payload properties for 2nd ordered response are:
      | error.detail.why | ["weather in scope \"main\" would stop: pinner@1.0.0 requires \"board\" ^1.0.0, and nobody would provide it."] |
    And the response payload properties for 3rd ordered response are:
      | structure.components['main/board'].status | active    |
      | structure.components['main/steps']        | undefined |

  Scenario: Whoever takes a component out is not asked about those that required it
    Given a PUT request to /_admin/apps/keeps-taken-out/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact   | noticeboard@1.0.0 |
      | scopes.main.components.weather.artifact | pinner@1.0.0      |
    And the request is executed
    And a 2nd ordered DELETE request to /_admin/apps/keeps-taken-out/scopes/main/components/board
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload property components['main/weather'] is "pending" for 2nd ordered response

  Scenario: A condition that nobody would answer any more is a reason like any other
    Given a PUT request to /_admin/apps/keeps-condition/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.house-device.artifact | registered-device@1.0.0 |
      | scopes.main.components.may-count.artifact    | doorkeeper@1.0.0        |
      | scopes.main.components.steps.artifact        | guarded-steps@1.0.0     |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/keeps-condition/composition
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | scopes.main.components.house-device.artifact | registered-device@1.0.0 |
      | scopes.main.components.steps.artifact        | guarded-steps@1.0.0     |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 409
    And the response payload properties for 2nd ordered response are:
      | error.detail.why | ["steps in scope \"main\" would stop: guarded-steps@1.0.0 is only used while \"may-count\" holds, and nobody would say whether it does."] |

  Scenario: Whoever types the command is told why, and which words to add
    Given a PUT request to /_admin/apps/keeps-typed/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact   | noticeboard@1.0.0 |
      | scopes.main.components.weather.artifact | pinner@1.0.0      |
    And the request is executed
    When the appd command is run with 'replace keeps-typed main board 2.0.0'
    Then the appd command's exit code is 1
    And the appd command's error output contains 'noticeboard@2.0.0 provides 2.0.0. Nothing was changed. To do it all the same, and have it wait until what is missing is there: --stop weather'

  Scenario: What was named stops, and waits until what it requires is there again
    Given a PUT request to /_admin/apps/keeps-named/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact   | noticeboard@1.0.0 |
      | scopes.main.components.weather.artifact | pinner@1.0.0      |
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/keeps-named/structure
    And a 3rd ordered PUT request to /_admin/apps/keeps-named/scopes/main/components/board
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload property artifact is "noticeboard@1.0.0" for 3rd ordered request
    When the appd command is run with 'replace keeps-named main board 2.0.0 --stop weather'
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | structure.components['main/board'].artifact | noticeboard@2.0.0 |
      | structure.components['main/weather'].status | pending           |
    And the response payload property components['main/weather'] is "active" for 3rd ordered response

  Scenario: One that was not named is a reason all the same
    Given a PUT request to /_admin/apps/keeps-unnamed/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact   | noticeboard@1.0.0 |
      | scopes.main.components.tides.artifact   | pinner@1.0.0      |
      | scopes.main.components.weather.artifact | pinner@1.0.0      |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/keeps-unnamed/scopes/main/components/board?stop=weather
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property artifact is "noticeboard@2.0.0" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 409
    And the response payload property error.message is 'tides in scope "main" would stop: pinner@1.0.0 requires "board" ^1.0.0, and noticeboard@2.0.0 provides 2.0.0. Nothing was changed. To do it all the same, and have them wait until what is missing is there: --stop tides,weather' for 2nd ordered response

  Scenario: What waits already keeps nothing from being released
    Given a PUT request to /_admin/apps/keeps-waiting/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.weather.artifact | pinner@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/keeps-waiting/scopes/main/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name     | board             |
      | artifact | noticeboard@2.0.0 |
    When the 2nd ordered request is executed
    Then the response status code is 200
    And the 2nd ordered response status code is 201
    And the response payload properties for 2nd ordered response are:
      | components['main/board']   | active  |
      | components['main/weather'] | pending |

  Scenario: Going back is refused where something has come to require the new version, and done once both go back
    Given a PUT request to /_admin/apps/keeps-back/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact   | noticeboard@2.0.0 |
      | scopes.main.components.weather.artifact | pinner@2.0.0      |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/keeps-back/scopes/main/components/board
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property artifact is "noticeboard@1.0.0" for 2nd ordered request
    And a 3rd ordered PUT request to /_admin/apps/keeps-back/composition
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | scopes.main.components.board.artifact   | noticeboard@1.0.0 |
      | scopes.main.components.weather.artifact | pinner@1.0.0      |
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 409
    And the response payload property error.code is "WOULD_STOP" for 2nd ordered response
    And the 3rd ordered response status code is 200
    And the response payload property components['main/weather'] is "active" for 3rd ordered response

  Scenario: A version that waits is not made everybody's in the place of one that runs, and can always be taken away
    Given a PUT request to /_admin/apps/keeps-variant/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact                         | noticeboard@1.0.0 |
      | scopes.main.components.weather.artifact                       | pinner@1.0.0      |
      | scopes.main.components.weather.variants.next.artifact         | pinner@2.0.0      |
      | scopes.main.components.weather.variants.next.audience.percent | 10                |
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/keeps-variant/scopes/main/components/weather/variants/next/promote
    And a 3rd ordered DELETE request to /_admin/apps/keeps-variant/scopes/main/components/weather/variants/next
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties are:
      | components['main/weather']      | active  |
      | components['main/weather~next'] | pending |
    And the 2nd ordered response status code is 409
    And the response payload properties for 2nd ordered response are:
      | error.detail.stops | ["main/weather"] |
    And the 3rd ordered response status code is 200

  Scenario: Whoever steers from another application is refused the same, and told why
    Given the scene command is run with 'rollout.mjs watched keeps-steered --steer main/weather --ahead'
    When the scene command is run with 'rollout.mjs press keeps-steered promote'
    Then the scene command's output has the following properties:
      | said.status | 422                                                                                                                                                                                                                         |
      | said.error  | weather in scope "main" would stop: pinner@2.0.0 requires "board" ^2.0.0, and noticeboard@1.0.0 provides 1.0.0. Nothing was changed. To do it all the same, and have it wait until what is missing is there: --stop weather |
      | offered     | 10                                                                                                                                                                                                                          |
      | steered     | 0                                                                                                                                                                                                                           |

  Scenario: What a component installed itself is not stopped either
    Given a PUT request to /_admin/apps/keeps-pieces/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact        | noticeboard@1.0.0                              |
      | scopes.main.components.notices.artifact      | bundle@1.0.0                                   |
      | scopes.main.components.notices.config.pieces | [{"name":"weather","artifact":"pinner@1.0.0"}] |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/keeps-pieces/scopes/main/components/board
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property artifact is "noticeboard@2.0.0" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 409
    And the response payload properties for 2nd ordered response are:
      | error.detail.stops | ["main/notices>weather"] |
