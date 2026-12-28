Feature: An answer goes on, for whoever wants to hear what happens
  Somebody who asks how things are gets an answer, and has to ask again to hear that they are different.
  A component can let its answer go on instead. It says up to where it has told, and the host asks it for
  the rest as soon as something has changed that the answer was made of. While nothing happens nothing is
  run. Whoever asked reads one answer, whichever version of the component says the next thing.

  Here somebody watches a row of dominoes fall.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |

  Scenario: Whoever asked once is told of what happens afterwards
    Given a PUT request to /_admin/apps/follows-told/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And the falling event stream with the following properties:
      | url | ${sys:host.url}/follows-told/main/rows/a/falling |
    And a 2nd ordered POST request to /follows-told/main/rows/a/tip
    And a request payload using an application/json empty content template for 2nd ordered request
    # (The second leans for an hour: the third is still to come, and the answer is not over.)
    And the request payload properties for 2nd ordered request are:
      | of    | 3    |
      | at    | 2    |
      | leans | 3600 |
    When the 2nd ordered request is executed
    Then the falling event stream has an event where:
      | domino | 1 |
    And the falling event stream has an event where:
      | domino | 2 |

  Scenario: Another version takes over in the middle, and nothing is told twice or left out
    Given a PUT request to /_admin/apps/follows-newer/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /follows-newer/main/rows/a/tip
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of | 9   |
      | ms | 500 |
    And the 2nd ordered request is executed
    When the helper command is run with 'overlap acceptance/features/appd/follows/watch-newer.json acceptance/features/appd/follows/replace-newer.json --once /follows-newer/main/rows/a:fell>2'
    Then the helper command's output has the following properties:
      | second.status        | 200                         |
      | first.status         | 200                         |
      | first.body[*].domino | [1, 2, 3, 4, 5, 6, 7, 8, 9] |
      | first.body[0].from   | dominoes@1.0.0              |
      | first.body[8].from   | dominoes@2.0.0              |

  Scenario: Whoever has signed out hears nothing more, and the answer ends
    Given a PUT request to /_admin/apps/follows-goodbye/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact  | greeter@1.0.0  |
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /follows-goodbye/main/rows/a/tip
    And the request header authorization is 'Bearer guest-ada' for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    # (What somebody is known as is remembered for three seconds. The sixth falls after ten.)
    And the request payload properties for 2nd ordered request are:
      | of    | 9  |
      | at    | 5  |
      | leans | 10 |
    And the 2nd ordered request is executed
    When the helper command is run with 'overlap acceptance/features/appd/follows/watch-goodbye.json acceptance/features/appd/follows/say-goodbye.json --once /follows-goodbye/main/rows/a:fell=5'
    Then the helper command's output has the following properties:
      | second.body.said     | goodbye         |
      | first.status         | 200             |
      | first.body[*].domino | [1, 2, 3, 4, 5] |

  Scenario: The answer ends for whoever signs out, also where nothing happens
    Given a PUT request to /_admin/apps/follows-quiet/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact  | greeter@1.0.0  |
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /follows-quiet/main/rows/a/tip
    And the request header authorization is 'Bearer guest-ada' for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of    | 9    |
      | at    | 1    |
      | leans | 3600 |
    And the 2nd ordered request is executed
    When the helper command is run with 'overlap acceptance/features/appd/follows/watch-quiet.json acceptance/features/appd/follows/leave-quiet.json --once first:0.domino=1'
    Then the helper command's output has the following properties:
      | second.body.said     | goodbye |
      | first.status         | 200     |
      | first.body[*].domino | [1]     |

  Scenario: Whoever has as many answers open as one may is refused one more, and somebody else is not
    Given a PUT request to /_admin/apps/follows-each/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | follows.each                             | 1              |
      | scopes.main.components.greeter.artifact  | greeter@1.0.0  |
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /follows-each/main/rows/a/tip
    And the request header authorization is 'Bearer guest-ada' for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of    | 3    |
      | at    | 1    |
      | leans | 3600 |
    And the 2nd ordered request is executed
    And the falling event stream with the following properties:
      | url                  | ${sys:host.url}/follows-each/main/rows/a/falling |
      | header.Authorization | Bearer guest-ada                                 |
    And the falling event stream has an event where:
      | domino | 1 |
    And the other event stream with the following properties:
      | url                  | ${sys:host.url}/follows-each/main/rows/a/falling |
      | header.Authorization | Bearer guest-noah                                |
    And a 3rd ordered GET request to /follows-each/main/rows/a/falling
    And the request header authorization is 'Bearer guest-ada' for 3rd ordered request
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 429
    And the response header retry-after is '"15"' for 3rd ordered response
    And the response payload property error.code is "TOO_MANY" for 3rd ordered response
    And the other event stream has an event where:
      | domino | 1 |

  Scenario: An application that has no room for more refuses whoever asks, and goes on for whoever is there
    Given a PUT request to /_admin/apps/follows-all/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | follows.all                              | 1              |
      | scopes.main.components.greeter.artifact  | greeter@1.0.0  |
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /follows-all/main/rows/a/tip
    And the request header authorization is 'Bearer guest-ada' for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of    | 3    |
      | at    | 1    |
      | leans | 3600 |
    And the 2nd ordered request is executed
    And the falling event stream with the following properties:
      | url                  | ${sys:host.url}/follows-all/main/rows/a/falling |
      | header.Authorization | Bearer guest-ada                                |
    And the falling event stream has an event where:
      | domino | 1 |
    And a 3rd ordered GET request to /follows-all/main/rows/a/falling
    And the request header authorization is 'Bearer guest-noah' for 3rd ordered request
    And a 4th ordered POST request to /follows-all/main/rows/a/tip
    And the request header authorization is 'Bearer guest-noah' for 4th ordered request
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | of    | 3    |
      | from  | 2    |
      | at    | 2    |
      | leans | 3600 |
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 3rd ordered response status code is 429
    And the falling event stream has an event where:
      | domino | 2 |

  Scenario: Through a device, whoever asked is told of what happens at the origin
    Given a PUT request to /_admin/apps/follows-device/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/follows-device on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | follows-device  |
    And the request is executed on edge
    And the falling event stream with the following properties:
      | url | ${sys:edge.url}/@follows-device/follows-device/main/rows/a/falling |
    And a 2nd ordered POST request to /follows-device/main/rows/a/tip
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of    | 3    |
      | at    | 2    |
      | leans | 3600 |
    When the 2nd ordered request is executed
    Then the falling event stream has an event where:
      | domino | 1 |
    And the falling event stream has an event where:
      | domino | 2 |

  Scenario: Where the device is cut off, they are told of what happens there
    Given a PUT request to /_admin/apps/follows-apart/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/follows-apart on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | follows-apart   |
    And the request is executed on edge
    And a 2nd ordered GET request to /@follows-apart/follows-apart/main/rows/a on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/follows-apart/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/follows-apart/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And the falling event stream with the following properties:
      | url | ${sys:edge.url}/@follows-apart/follows-apart/main/rows/a/falling |
    And a 5th ordered POST request to /@follows-apart/follows-apart/main/rows/a/tip on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | of    | 3    |
      | at    | 1    |
      | leans | 3600 |
    When the 5th ordered request is executed on edge
    Then the falling event stream has an event where:
      | domino | 1 |
    And the response header x-appd-offline is '"true"' for 5th ordered response on edge

  Scenario: A device that is cut off has room for as many of each, and no more
    Given a PUT request to /_admin/apps/follows-room/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | follows.each                             | 1              |
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/follows-room on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | follows-room    |
    And the request is executed on edge
    And a 2nd ordered GET request to /@follows-room/follows-room/main/rows/a on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/follows-room/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/follows-room/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /@follows-room/follows-room/main/rows/a/tip on edge
    And the request header x-subject is 'ada' for 5th ordered request on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | of    | 3    |
      | at    | 1    |
      | leans | 3600 |
    And the 5th ordered request is executed on edge
    And the falling event stream with the following properties:
      | url              | ${sys:edge.url}/@follows-room/follows-room/main/rows/a/falling |
      | header.X-Subject | ada                                                            |
    And the falling event stream has an event where:
      | domino | 1 |
    And the other event stream with the following properties:
      | url              | ${sys:edge.url}/@follows-room/follows-room/main/rows/a/falling |
      | header.X-Subject | noah                                                           |
    And a 6th ordered GET request to /@follows-room/follows-room/main/rows/a/falling on edge
    And the request header x-subject is 'ada' for 6th ordered request on edge
    When the 6th ordered request is executed on edge
    Then the 6th ordered response status code is 429 on edge
    And the other event stream has an event where:
      | domino | 1 |

  Scenario: Once the line is back the answer of the device ends, for the origin says what comes next
    Given a PUT request to /_admin/apps/follows-back/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /follows-back/main/rows/a/tip
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of    | 9    |
      | at    | 2    |
      | leans | 3600 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /follows-back/main/rows/a fell=2'
    And a PUT request to /_edge/nodes/follows-back on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | follows-back    |
    And the request is executed on edge
    And a 2nd ordered GET request to /@follows-back/follows-back/main/rows/a on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/follows-back/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/follows-back/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    When the helper command is run with 'overlap acceptance/features/appd/follows/watch-back.json acceptance/features/appd/follows/link-back.json --to http://127.0.0.1:8790 --once first:1.domino=2'
    Then the helper command's output has the following properties:
      | second.body.link     | up     |
      | first.status         | 200    |
      | first.body[*].domino | [1, 2] |

  Scenario: Whoever then asks from where they are is told the rest by the origin, and nothing is left out
    Given a PUT request to /_admin/apps/follows-rest/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /follows-rest/main/rows/a/tip
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of    | 5    |
      | at    | 2    |
      | leans | 3600 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /follows-rest/main/rows/a fell=2'
    And a PUT request to /_edge/nodes/follows-rest on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | follows-rest    |
    And the request is executed on edge
    And a 2nd ordered GET request to /@follows-rest/follows-rest/main/rows/a on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/follows-rest/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/follows-rest/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /@follows-rest/follows-rest/main/rows/a/tip on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | of    | 5    |
      | from  | 3    |
      | at    | 3    |
      | leans | 3600 |
    And the 5th ordered request is executed on edge
    And a 6th ordered POST request to /_edge/nodes/follows-rest/link on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload properties for 6th ordered request on edge are:
      | up | true |
    And the 6th ordered request is executed on edge
    And the helper command is run with 'until /follows-rest/main/rows/a fell=3'
    And the falling event stream with the following properties:
      | url | ${sys:edge.url}/@follows-rest/follows-rest/main/rows/a/falling?after=3 |
    And a 3rd ordered POST request to /follows-rest/main/rows/a/tip
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | of   | 5 |
      | from | 4 |
    When the 3rd ordered request is executed
    Then the falling event stream has an event where:
      | domino | 4 |
      | after  | 3 |
    And the falling event stream has an event where:
      | domino | 5 |
