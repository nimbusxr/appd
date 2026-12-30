Feature: What follows a change goes on with no connection
  A machine that the operator enrolled does what follows a change by itself while it is cut off: a
  device, or the server of a building. The same holds as at the origin: at least once after every
  change, one run at a time for each record, and again until it succeeds.

  When the line is back the origin does it as well, in the order in which it happened, with the times
  and ids that the machine had. So both come to the same, and nothing counts twice. Somebody's own
  phone does not do this: what they changed is followed once it has arrived.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    # The printer of the building (models/mappings/printer.json).
    And the mocked printer service with the following properties:
      | url | ${sys:models.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |
    And the there command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |
    And the building command with the following properties:
      | command | mise exec -- node building.mjs |
      | dir     | scenes                         |
      | timeout | 2m                             |

  Scenario: A device that is cut off does by itself what follows a change
    Given a PUT request to /_admin/apps/cut-falls/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/cut-falls-1 on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | cut-falls       |
      | scopes | ["main"]        |
    And the request is executed on edge
    And the appd command is run with 'enrol cut-falls cut-falls-1 --node http://127.0.0.1:8790 --scopes main'
    And a 2nd ordered POST request to /_edge/nodes/cut-falls-1/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/cut-falls-1/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@cut-falls-1/cut-falls/main/rows/a/tip on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | of | 5 |
    And a 2nd ordered GET request to /cut-falls/main/rows/a
    When the 4th ordered request is executed on edge
    And the there command is run with 'until http://127.0.0.1:8790/@cut-falls-1/cut-falls/main/rows/a fell=5 --steady 2'
    And the 2nd ordered request is executed
    Then the there command's output has the following properties:
      | domino[1].runs | 1    |
      | domino[2].runs | 1    |
      | domino[5].runs | 1    |
      | domino[6].runs | null |
    And the response payload property fell is 0 for 2nd ordered response

  Scenario: What a device did after a change counts once when the line is back
    Given a PUT request to /_admin/apps/cut-back/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/cut-back-1 on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | cut-back        |
      | scopes | ["main"]        |
    And the request is executed on edge
    And the appd command is run with 'enrol cut-back cut-back-1 --node http://127.0.0.1:8790 --scopes main'
    And a 2nd ordered POST request to /_edge/nodes/cut-back-1/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/cut-back-1/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@cut-back-1/cut-back/main/rows/a/tip on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | of | 5 |
    And the 4th ordered request is executed on edge
    And the there command is run with 'until http://127.0.0.1:8790/@cut-back-1/cut-back/main/rows/a fell=5'
    And a 5th ordered POST request to /_edge/nodes/cut-back-1/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | true |
    And a 6th ordered GET request to /_edge/nodes/cut-back-1 on edge
    When the 5th ordered request is executed on edge
    And the helper command is run with 'until /cut-back/main/rows/a fell=5 --steady 3'
    And the there command is run with 'until http://127.0.0.1:8790/@cut-back-1/cut-back/main/rows/a fell=5'
    And the 6th ordered request is executed on edge
    Then the helper command's output has the following properties:
      | domino[1].runs   | 1 |
      | domino[1].pushed | 1 |
      | domino[3].runs   | 1 |
      | domino[5].runs   | 1 |
      | domino[5].pushed | 1 |
    And the there command's output has the following properties:
      | domino[1].runs   | 1 |
      | domino[5].runs   | 1 |
      | domino[5].pushed | 1 |
    And the response payload properties for 6th ordered response on edge are:
      | outbox.pending | 0 |
      | outbox.refused | 0 |

  Scenario: The line comes back in the middle, and the origin goes on where the device was
    Given a PUT request to /_admin/apps/cut-midway/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/cut-midway-1 on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | cut-midway      |
      | scopes | ["main"]        |
    And the request is executed on edge
    And the appd command is run with 'enrol cut-midway cut-midway-1 --node http://127.0.0.1:8790 --scopes main'
    And a 2nd ordered POST request to /_edge/nodes/cut-midway-1/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/cut-midway-1/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@cut-midway-1/cut-midway/main/rows/a/tip on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | of | 5   |
      | ms | 700 |
    And the 4th ordered request is executed on edge
    And the there command is run with 'until http://127.0.0.1:8790/@cut-midway-1/cut-midway/main/rows/a fell=2'
    And a 5th ordered POST request to /_edge/nodes/cut-midway-1/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | true |
    When the 5th ordered request is executed on edge
    And the helper command is run with 'until /cut-midway/main/rows/a fell=5 --steady 3'
    And the there command is run with 'until http://127.0.0.1:8790/@cut-midway-1/cut-midway/main/rows/a fell=5'
    Then the helper command's output has the following properties:
      | domino[1].runs | 1 |
      | domino[2].runs | 1 |
      | domino[3].runs | 1 |
      | domino[4].runs | 1 |
      | domino[5].runs | 1 |
    And the there command's output has the following properties:
      | domino[2].runs | 1 |
      | domino[3].runs | 1 |
      | domino[5].runs | 1 |

  Scenario: What the origin was to run later is run by the device, if the line is cut by then
    Given a PUT request to /_admin/apps/cut-later/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/cut-later-1 on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | cut-later       |
      | scopes | ["main"]        |
    And the request is executed on edge
    And the appd command is run with 'enrol cut-later cut-later-1 --node http://127.0.0.1:8790 --scopes main'
    And a 2nd ordered POST request to /_edge/nodes/cut-later-1/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /@cut-later-1/cut-later/main/rows/a/tip on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | of    | 3  |
      | at    | 2  |
      | leans | 10 |
    And the 3rd ordered request is executed on edge
    And the helper command is run with 'until /cut-later/main/rows/a domino.2.runs=1'
    And a 4th ordered GET request to /@cut-later-1/cut-later/main/rows/a on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/cut-later-1/sync on edge
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /_edge/nodes/cut-later-1/link on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload properties for 6th ordered request on edge are:
      | up | false |
    When the 6th ordered request is executed on edge
    And the there command is run with 'until http://127.0.0.1:8790/@cut-later-1/cut-later/main/rows/a fell=3 --within 30'
    Then the there command's output has the following properties:
      | domino[2].runs | 2 |
      | domino[3].runs | 1 |

  Scenario: A run that fails on the device leaves nothing behind there, and holds up nobody else
    Given a PUT request to /_admin/apps/cut-sticks/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/cut-sticks-1 on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | cut-sticks      |
      | scopes | ["main"]        |
    And the request is executed on edge
    And the appd command is run with 'enrol cut-sticks cut-sticks-1 --node http://127.0.0.1:8790 --scopes main'
    And a 2nd ordered POST request to /_edge/nodes/cut-sticks-1/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/cut-sticks-1/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@cut-sticks-1/cut-sticks/main/rows/a/tip on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | of     | 3 |
      | at     | 2 |
      | sticks | 1 |
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /@cut-sticks-1/cut-sticks/main/rows/b/tip on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | of | 3 |
    And the 5th ordered request is executed on edge
    And the there command is run with 'until http://127.0.0.1:8790/@cut-sticks-1/cut-sticks/main/rows/b fell=3'
    And a 6th ordered GET request to /@cut-sticks-1/cut-sticks/main/rows/a on edge
    And a 7th ordered POST request to /_edge/nodes/cut-sticks-1/link on edge
    And a request payload using an application/json empty content template for 7th ordered request on edge
    And the request payload properties for 7th ordered request on edge are:
      | up | true |
    When the 6th ordered request is executed on edge
    And the 7th ordered request is executed on edge
    And the helper command is run with 'until /cut-sticks/main/rows/a fell=3 --steady 2'
    Then the response payload properties for 6th ordered response on edge are:
      | fell           | 1    |
      | domino[2].runs | null |
    And the helper command's output has the following properties:
      | domino[2].runs | 2 |
      | domino[3].runs | 1 |

  Scenario: A component may leave it to the origin
    Given a PUT request to /_admin/apps/cut-patient/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | patient-dominoes@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/cut-patient-1 on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | cut-patient     |
      | scopes | ["main"]        |
    And the request is executed on edge
    And the appd command is run with 'enrol cut-patient cut-patient-1 --node http://127.0.0.1:8790 --scopes main'
    And a 2nd ordered POST request to /_edge/nodes/cut-patient-1/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/cut-patient-1/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@cut-patient-1/cut-patient/main/rows/a/tip on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | of | 3 |
    And a 5th ordered POST request to /_edge/nodes/cut-patient-1/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | true |
    When the 4th ordered request is executed on edge
    And the there command is run with 'until http://127.0.0.1:8790/@cut-patient-1/cut-patient/main/rows/a domino.1.pushed=1 --steady 3'
    And the 5th ordered request is executed on edge
    And the helper command is run with 'until /cut-patient/main/rows/a fell=3 --steady 2'
    Then the there command's output has the following properties:
      | domino[1].pushed | 1    |
      | domino[1].runs   | null |
    And the helper command's output has the following properties:
      | domino[1].runs | 1 |
      | domino[3].runs | 1 |

  Scenario: Somebody's own device leaves it to the origin
    Given a PUT request to /_admin/apps/cut-own/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/cut-own-1 on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | cut-own         |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/cut-own-1/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/cut-own-1/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@cut-own-1/cut-own/main/rows/a/tip on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | of | 3 |
    And a 5th ordered POST request to /_edge/nodes/cut-own-1/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | true |
    When the 4th ordered request is executed on edge
    And the there command is run with 'until http://127.0.0.1:8790/@cut-own-1/cut-own/main/rows/a domino.1.pushed=1 --steady 3'
    And the 5th ordered request is executed on edge
    And the helper command is run with 'until /cut-own/main/rows/a fell=3 --steady 2'
    Then the there command's output has the following properties:
      | domino[1].pushed | 1    |
      | domino[1].runs   | null |
    And the helper command's output has the following properties:
      | domino[1].runs | 1 |
      | domino[3].runs | 1 |

  @building
  Scenario: A server that is cut off prints what follows a change, and the cloud does not print it again
    Given the building service with the following properties:
      | url | http://127.0.0.1:8768 |
    And a POST request to /_admin/apps/cut-prints/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact               | roaming-lookout@1.0.0 |
      | config.outside.printer | {}                    |
    And the request is executed
    And the appd command is run with 'enrol cut-prints default --node http://127.0.0.1:8768 --scopes main --asks printer'
    And a POST request to /_edge/nodes/default/sync on building
    And the request is executed on building
    And a 2nd ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 2nd ordered request on building
    And the request payload properties for 2nd ordered request on building are:
      | up | false |
    And the 2nd ordered request is executed on building
    And a 3rd ordered POST request to /cut-prints/main/errands/slip on building
    And a request payload using an application/json empty content template for 3rd ordered request on building
    And the request payload properties for 3rd ordered request on building are:
      | system    | printer             |
      | path      | /cut-prints/slips   |
      | body.text | Emma, to be fetched |
    And the 3rd ordered request is executed on building
    And the there command is run with 'until http://127.0.0.1:8768/cut-prints/main/notes/slip "heard.printed=Emma, to be fetched"'
    And a 4th ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 4th ordered request on building
    And the request payload properties for 4th ordered request on building are:
      | up | true |
    And a 5th ordered GET request to /_edge/nodes/default on building
    When the 4th ordered request is executed on building
    And the helper command is run with 'until /cut-prints/main/notes/slip "heard.printed=Emma, to be fetched" --steady 3'
    And the 5th ordered request is executed on building
    Then the there command's output has the following properties:
      | heard.printed | Emma, to be fetched |
    And the helper command's output has the following properties:
      | heard.printed | Emma, to be fetched |
    And the response payload property outbox.pending is 0 for 5th ordered response on building
    And the mocked POST request to path /printer/cut-prints/slips named slip was received by printer
    And the mocked request named slip on printer was received exactly 1 time

  Scenario: The machine of a building dies in the middle, and goes on where it was
    Given a PUT request to /_admin/apps/cut-died/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    When the building command is run with 'died cut-died'
    Then the building command's output has the following properties:
      | before  | 1 1 - - - |
      | alone   | 1 1 1 1 1 |
      | told    | - - - - - |
      | origin  | 1 1 1 1 1 |
      | refused | 0         |

  Scenario: What a handheld did by itself counts once at the building's machine, and once at the origin
    Given a PUT request to /_admin/apps/cut-walked/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    When the building command is run with 'walked cut-walked'
    Then the building command's output has the following properties:
      | alone   | 1 1 1 - - |
      | box     | 1 1 1 - - |
      | other   | 1 1 1 - - |
      | origin  | 1 1 1 - - |
      | refused | 0         |
