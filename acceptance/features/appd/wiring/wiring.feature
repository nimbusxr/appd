Feature: How components hook into each other
  Beyond requiring and providing a capability, a component puts entries in another's table,
  owns some of them outright, and serves addresses. This is shown with a noticeboard, which
  knows nothing of shops or screens: it has pages, each one team's, and notes that anyone pins
  to a page. What the board answers is what it has been given for whoever asks, and the wiring
  says who is connected to whom and what waits.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A note pinned to a page nobody has yet waits, and the wiring says what for
    Given a POST request to /_admin/apps/wiring-waits/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | noticeboard@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/wiring-waits/scopes/main/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact   | pinner@1.0.0                                                                                                          |
      | name       | weather                                                                                                               |
      | config.pin | [{"operation":"note","id":"forecast","data":{"page":"news"}},{"operation":"note","id":"always","data":{"page":null}}] |
    And a 3rd ordered GET request to /wiring-waits/main/board
    And a 4th ordered GET request to /_admin/apps/wiring-waits/wiring
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response payload properties for 3rd ordered response are:
      | pages | []         |
      | notes | ["always"] |
    And the response payload properties for 4th ordered response are:
      | scopes.main.weather.status                   | active                                   |
      | scopes.main.weather.uses[0].from             | main/noticeboard                         |
      | scopes.main.weather.extends[1].id            | forecast                                 |
      | scopes.main.weather.extends[1].waitingFor[0] | {"field":"page","op":"page","id":"news"} |
      | waiting[0].component                         | weather                                  |
      | waiting[0].what                              | note "forecast" of board                 |
      | waiting[0].why                               | there is no page "news"                  |

  Scenario: The note is there once the page's owner arrives, whichever came first
    Given a POST request to /_admin/apps/wiring-arrives/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact   | pinner@1.0.0                                                  |
      | name       | weather                                                       |
      | config.pin | [{"operation":"note","id":"forecast","data":{"page":"news"}}] |
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/wiring-arrives/scopes/main/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact | noticeboard@1.0.0 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /_admin/apps/wiring-arrives/scopes/main/components
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact   | news-desk@1.0.0                                                |
      | config.pin | [{"operation":"page","id":"news","data":{"path":"news/:day"}}] |
    And a 4th ordered GET request to /wiring-arrives/main/board
    And a 5th ordered GET request to /_admin/apps/wiring-arrives/wiring
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 3rd ordered response status code is 201
    And the response payload properties for 4th ordered response are:
      | pages | ["news"]     |
      | notes | ["forecast"] |
    And the response payload properties for 5th ordered response are:
      | waiting                                             | []                                                                      |
      | scopes.main['news-desk'].owns[0]                    | {"capability":"board","operation":"page","id":"news","registered":true} |
      | scopes.main.noticeboard.provides[0].operations.page | {"exclusive":true,"entries":1,"waiting":0,"from":1}                     |

  Scenario: A second owner of a page is refused with both named, and nothing changes
    Given a POST request to /_admin/apps/wiring-owner/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | noticeboard@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/wiring-owner/scopes/main/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact   | news-desk@1.0.0                                                |
      | config.pin | [{"operation":"page","id":"news","data":{"path":"news/:day"}}] |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /_admin/apps/wiring-owner/scopes/main/components
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact   | gazette@1.0.0                                                |
      | config.pin | [{"operation":"page","id":"news","data":{"path":"gazette"}}] |
    And a 4th ordered GET request to /_admin/apps/wiring-owner/scopes/main/components/gazette
    And a 5th ordered GET request to /wiring-owner/main/board
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 3rd ordered response status code is 409
    And the response payload properties for 3rd ordered response are:
      | error.code    | CONFLICT                                                                          |
      | error.message | main/news-desk and main/gazette both claim page "news" of "board" in scope "main" |
    And the 4th ordered response status code is 404
    And the response payload property pages is '["news"]' for 5th ordered response

  Scenario: An entry that has one owner cannot be registered by a component that did not claim it
    Given a POST request to /_admin/apps/wiring-unclaimed/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | noticeboard@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/wiring-unclaimed/scopes/main/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact   | pinner@1.0.0                                              |
      | name       | jobs                                                      |
      | config.pin | [{"operation":"page","id":"jobs","data":{"path":"jobs"}}] |
    And a 3rd ordered GET request to /_admin/apps/wiring-unclaimed/wiring
    And a 4th ordered GET request to /wiring-unclaimed/main/board
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the response payload properties for 3rd ordered response are:
      | scopes.main.jobs.status | failed        |
      | waiting[0].component    | jobs          |
      | waiting[0].what         | the component |
    And the response payload properties for 3rd ordered response match:
      | waiting[0].why | .*registers page "jobs" with "board", where each has one owner: its manifest has to claim it.* |
    And the response payload property pages is '[]' for 4th ordered response

  Scenario: The board's own check of a page still decides whether it is taken
    Given a POST request to /_admin/apps/wiring-hook/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | noticeboard@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/wiring-hook/scopes/main/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact   | news-desk@1.0.0                              |
      | config.pin | [{"operation":"page","id":"news","data":{}}] |
    And a 3rd ordered GET request to /_admin/apps/wiring-hook/wiring
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties for 3rd ordered response are:
      | scopes.main['news-desk'].status             | failed                                 |
      | scopes.main['news-desk'].owns[0].registered | false                                  |
      | waiting[0].why                              | it did not start: a page says its path |

  Scenario: An address that is everything under a path is given what is under it
    Given a POST request to /_admin/apps/wiring-under/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | noticeboard@1.0.0 |
    And a 2nd ordered GET request to /wiring-under/main/board/news/2026-12-17/late
    And a 3rd ordered GET request to /wiring-under/main/board
    And a 4th ordered GET request to /wiring-under/main/board/about
    And a 5th ordered GET request to /wiring-under/main/board/about/us
    And a 6th ordered GET request to /wiring-under/main/boards
    When the request is executed
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    Then the response payload property under is 'news/2026-12-17/late' for 2nd ordered response
    And the response payload property under is '""' for 3rd ordered response
    And the response payload property about is 'a board anyone pins to' for 4th ordered response
    And the response payload property under is 'about/us' for 5th ordered response
    And the 6th ordered response status code is 404

  Scenario: A capability says what it implements, for whoever looks for one of its kind
    Given a POST request to /_admin/apps/wiring-implements/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | noticeboard@1.0.0 |
    And a 2nd ordered GET request to /_admin/apps/wiring-implements/wiring
    And a 3rd ordered GET request to /_admin/apps/wiring-implements/structure
    When the request is executed
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | scopes.main.noticeboard.provides[0].capability        | board           |
      | scopes.main.noticeboard.provides[0].implements.boards | {"at":"/board"} |
      | scopes.main.noticeboard.serves[0].path                | /board/*        |
    And the response payload property structure.capabilities['main/cap:board'].implements.boards.at is '/board' for 3rd ordered response

  Scenario: A note on a page that is offered to some people only waits for everyone else
    Given a POST request to /_admin/apps/wiring-audience/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | noticeboard@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/wiring-audience/scopes/main/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact   | news-desk@1.0.0 |
      | config.pin | []              |
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/wiring-audience/scopes/main/components/news-desk/variants/trial
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact          | news-desk@1.0.0                                                |
      | config.pin        | [{"operation":"page","id":"news","data":{"path":"news/:day"}}] |
      | audience.percent  | 0                                                              |
      | audience.subjects | ["ada"]                                                        |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /_admin/apps/wiring-audience/scopes/main/components
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | artifact   | pinner@1.0.0                                                  |
      | name       | weather                                                       |
      | config.pin | [{"operation":"note","id":"forecast","data":{"page":"news"}}] |
    And a 5th ordered GET request to /wiring-audience/main/board
    And the request header x-subject is 'ada' for 5th ordered request
    And a 6th ordered GET request to /wiring-audience/main/board
    And the request header x-subject is 'bob' for 6th ordered request
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    Then the response payload properties for 5th ordered response are:
      | pages | ["news"]     |
      | notes | ["forecast"] |
    And the response payload properties for 6th ordered response are:
      | pages | [] |
      | notes | [] |
