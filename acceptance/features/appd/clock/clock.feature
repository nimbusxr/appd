Feature: A component is run every so often with nobody asking
  Some things are only noticed by somebody who looks: that a shipment did not leave, that a job
  was begun and never finished. Nobody comes to ask about what did not happen. So a component may
  say in its manifest what of it is to be run, and how often. The host does it for as long as the
  component is installed: once each time, however many processes serve the application, and as
  nobody. Where a device cannot reach the origin, it does it itself.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the node command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |

  Scenario: It is run each time once
    Given a PUT request to /_admin/apps/clock-once/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.heartbeat.artifact | heartbeat@1.0.0 |
    And the request is executed
    When the helper command is run with 'grows /clock-once/main/beats beat home --for 5 --each 1'
    Then the helper command's output has the following properties:
      | beat | once each time |
      | home | once each time |

  # (Two that were run before it went may only arrive now.)
  Scenario: It ends with the component, and leaves nothing behind
    Given a PUT request to /_admin/apps/clock-gone/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.heartbeat.artifact | heartbeat@1.0.0 |
    And the request is executed
    And the helper command is run with 'until /_admin/apps/clock-gone/counts counts.main/heartbeat.$answered.total>3'
    And a 2nd ordered DELETE request to /_admin/apps/clock-gone/scopes/main/components/heartbeat
    When the 2nd ordered request is executed
    And the helper command is run with 'grows /_admin/apps/clock-gone/counts counts.main/heartbeat.$answered.total --for 5'
    Then the helper command's output has a line matching '"counts.main/heartbeat.\$answered.total": [012],?$'

  Scenario: A device that is cut off goes on with it, but for what is the origin's alone
    Given a PUT request to /_admin/apps/clock-cut/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.heartbeat.artifact | heartbeat@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/clock-cut-1 on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | clock-cut       |
      | scopes | ["main"]        |
    And the request is executed on edge
    And the appd command is run with 'enrol clock-cut clock-cut-1 --node http://127.0.0.1:8790 --scopes main'
    And a 2nd ordered POST request to /_edge/nodes/clock-cut-1/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/clock-cut-1/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    When the helper command is run with 'grows ${sys:edge.url}/@clock-cut-1/clock-cut/main/beats beat home --for 5 --each 1'
    Then the helper command's output has a line matching '"beat": "once each time",?$'
    And the helper command's output has a line matching '"home": "0 times in .*"$'

  Scenario: What it did with it there is the origin's too, once it is back
    Given a PUT request to /_admin/apps/clock-back/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.heartbeat.artifact | heartbeat@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/clock-back-1 on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | clock-back      |
      | scopes | ["main"]        |
    And the request is executed on edge
    And the appd command is run with 'enrol clock-back clock-back-1 --node http://127.0.0.1:8790 --scopes main'
    And a 2nd ordered POST request to /_edge/nodes/clock-back-1/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/clock-back-1/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And the helper command is run with 'grows ${sys:edge.url}/@clock-back-1/clock-back/main/beats beat --for 5'
    And a 4th ordered POST request to /_edge/nodes/clock-back-1/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | true |
    When the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/clock-back-1/sync on edge
    And the 5th ordered request is executed on edge
    And the node command is run with 'until ${sys:edge.url}/_edge/nodes/clock-back-1 outbox.applied>4'
    And the helper command is run with 'until /clock-back/main/beats elsewhere>4 --within 10'
    Then the helper command's output has a line matching '"elsewhere": ([5-9]|[1-9][0-9]),?$'
    And the node command's output has the following properties:
      | outbox.refused | 0 |

  @asvs:8.2.1
  Scenario: Nobody outside can have it run
    Given a PUT request to /_admin/apps/clock-outside/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.heartbeat.artifact | heartbeat@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /clock-outside/main/_every/heartbeat/Beat
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 404
    And the response payload properties for 2nd ordered response are:
      | error.code | NO_ROUTE |

  # (The 3rd names something that may be read, and it is.)
  @asvs:8.2.1
  Scenario: Nor by asking to read it after a change
    Given a PUT request to /_admin/apps/clock-after/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.heartbeat.artifact | heartbeat@1.0.0 |
      | scopes.main.components.turns.artifact     | turns@1.0.0     |
    And the request is executed
    And a PUT request to /_edge/nodes/clock-after-1 on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | clock-after     |
      | scopes | ["main"]        |
    And the request is executed on edge
    And the appd command is run with 'enrol clock-after clock-after-1 --node http://127.0.0.1:8790 --scopes main'
    And a 2nd ordered POST request to /_edge/nodes/clock-after-1/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/clock-after-1/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 2nd ordered POST request to /clock-after/main/turns
    And the request header x-then is "/_every/heartbeat/Beat" for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    And a 3rd ordered POST request to /clock-after/main/turns
    And the request header x-then is "/turns" for 3rd ordered request
    And a request payload using an application/json empty content template for 3rd ordered request
    And a 4th ordered POST request to /@clock-after-1/clock-after/main/turns on edge
    And the request header x-then is "/_every/heartbeat/Beat" for 4th ordered request on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed on edge
    Then the response payload properties for 2nd ordered response are:
      | status | 201  |
      | then   | null |
    And the response payload properties for 3rd ordered response are:
      | status    | 201 |
      | then.rung | 2   |
    And the response payload properties for 4th ordered response on edge are:
      | status | 201  |
      | then   | null |
