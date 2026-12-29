Feature: Somebody who cannot be told apart is not taken for nobody
  A component of the application says whose a session is. Where it breaks down over the question, it
  has not said that it is nobody's: whoever asks may well be signed in. To send them to sign in would
  lose them what they were doing, and to take them for somebody new would give them somebody else's
  place. So nothing is done on it and nothing is remembered of it. They are told to ask again in a
  moment, and are who they were.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the wire fault proxy with the following properties:
      | url | http://127.0.0.1:8474 |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  Scenario: Whoever cannot be told apart is asked to try again, and is who they were as soon as they can
    Given a PUT request to /_admin/apps/who-again/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact    | greeter@1.0.0 |
      | scopes.main.components.greeter.config.over | ["ada"]       |
    And the request is executed
    And a 2nd ordered GET request to /who-again/main/greeter
    And the request header authorization is "Bearer ada" for 2nd ordered request
    And a 3rd ordered PUT request to /_admin/apps/who-again/composition
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | scopes.main.components.greeter.artifact    | greeter@1.0.0 |
      | scopes.main.components.greeter.config.over | []            |
    And a 4th ordered GET request to /who-again/main/greeter
    And the request header authorization is "Bearer ada" for 4th ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 2nd ordered response status code is 503
    And the response header retry-after is '"1"' for 2nd ordered response
    And the response payload property error.code is "ASK_AGAIN" for 2nd ordered response
    And the 4th ordered response status code is 200
    And the response payload property hello is "ada" for 4th ordered response

  Scenario: Where anybody may come in they are not taken for somebody new either
    Given a PUT request to /_admin/apps/who-door/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact    | greeter@1.0.0 |
      | scopes.main.components.greeter.config.over | ["grace"]     |
    And the request is executed
    And a 2nd ordered GET request to /who-door/main/greeter/door
    And the request header authorization is "Bearer grace" for 2nd ordered request
    And a 3rd ordered GET request to /who-door/main/greeter/door
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 503
    And the response payload property error.code is "ASK_AGAIN" for 2nd ordered response
    And the 3rd ordered response status code is 200
    And the response payload property hello is null for 3rd ordered response

  Scenario: Whoever the component refuses is told to sign in
    Given a PUT request to /_admin/apps/who-stranger/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact | greeter@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /who-stranger/main/greeter
    And the request header authorization is "Bearer stranger-1" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 401
    And the response payload property error.code is "SIGN_IN" for 2nd ordered response

  Scenario: A browser is given the page all the same, which is nobody's in particular
    Given a PUT request to /_admin/apps/who-page/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact    | greeter@1.0.0 |
      | scopes.main.components.greeter.config.over | [""]          |
      | scopes.main.components.desk.artifact       | shell@1.0.0   |
      | scopes.main.components.desk.web            | leaflet@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /who-page/main/desk/ticket/T-7
    And the request header accept is "text/html,application/xhtml+xml" for 2nd ordered request
    And a 3rd ordered GET request to /who-page/main/desk/ticket/T-7
    And the request header accept is "application/json" for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response body contains "<title>Leaflet</title>" for 2nd ordered response
    And the 3rd ordered response status code is 503

  Scenario: A change they send again with its key is made once, and is theirs
    Given a PUT request to /_admin/apps/who-change/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact | greeter@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /who-change/main/greeter/book
    And the request header authorization is "Bearer hiccup-edith" for 2nd ordered request
    And the request header idempotency-key is "who-change-1" for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    And a 3rd ordered POST request to /who-change/main/greeter/book
    And the request header authorization is "Bearer hiccup-edith" for 3rd ordered request
    And the request header idempotency-key is "who-change-1" for 3rd ordered request
    And a request payload using an application/json empty content template for 3rd ordered request
    And a 4th ordered GET request to /who-change/main/greeter/book
    And the request header authorization is "Bearer hiccup-edith" for 4th ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 2nd ordered response status code is 503
    And the 3rd ordered response status code is 201
    And the response payload properties for 4th ordered response are:
      | signed[0] | hiccup-edith |
      | signed[1] | undefined    |

  Scenario: A change without a key is made as soon as it can be told whose it is
    Given a PUT request to /_admin/apps/who-keyless/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact | greeter@1.0.0   |
      | scopes.main.components.steps.artifact   | two-steps@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /who-keyless/main/steps
    And the request header authorization is "Bearer hiccup-otto" for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    And a 3rd ordered GET request to /who-keyless/main/steps
    And the request header authorization is "Bearer lou" for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response payload properties for 3rd ordered response are:
      | first  | 1 |
      | second | 1 |

  Scenario: Where it cannot be told for long, a change without a key is not kept, to be made when nobody waits for it
    Given a PUT request to /_admin/apps/who-turned-down/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact    | greeter@1.0.0   |
      | scopes.main.components.greeter.config.over | ["rosa"]        |
      | scopes.main.components.steps.artifact      | two-steps@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /who-turned-down/main/steps
    And the request header authorization is "Bearer rosa" for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    And a 3rd ordered GET request to /who-turned-down/main/steps
    And the request header authorization is "Bearer lou" for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 503
    And the response payload property error.code is "ASK_AGAIN" for 2nd ordered response
    And the response payload property first is 0 for 3rd ordered response

  Scenario: On a device that cannot reach the origin it is the same
    Given a PUT request to /_admin/apps/who-device/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact    | greeter@1.0.0 |
      | scopes.main.components.greeter.config.over | ["ida"]       |
    And the request is executed
    And a PUT request to /_edge/nodes/who-device on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | who-device      |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/who-device/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/who-device/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered GET request to /@who-device/who-device/main/greeter on edge
    And the request header authorization is "Bearer ida" for 4th ordered request on edge
    And a 5th ordered GET request to /@who-device/who-device/main/greeter on edge
    And the request header authorization is "Bearer lise" for 5th ordered request on edge
    When the 4th ordered request is executed on edge
    And the 5th ordered request is executed on edge
    Then the 4th ordered response status code is 503 on edge
    And the response payload property error.code is "ASK_AGAIN" for 4th ordered response on edge
    And the 5th ordered response status code is 200 on edge
    And the response payload property hello is "lise" for 5th ordered response on edge

  Scenario: Nor is somebody told to sign in where the origin is slow to say who they are
    Given a PUT request to /_admin/apps/who-slow/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact | greeter@1.0.0 |
      | scopes.main.components.greeter.embed    | false         |
    And the request is executed
    And a PUT request to /_edge/nodes/who-slow on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | http://127.0.0.1:8807 |
      | app    | who-slow              |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/who-slow/sync on edge
    And the 2nd ordered request is executed on edge
    And the who-slow connection hangs
    And a 3rd ordered GET request to /@who-slow/who-slow/main/greeter on edge
    And the request header authorization is "Bearer ada" for 3rd ordered request on edge
    And a 4th ordered GET request to /@who-slow/who-slow/main/greeter on edge
    And the request header authorization is "Bearer ada" for 4th ordered request on edge
    And a 5th ordered GET request to /@who-slow/who-slow/main/greeter on edge
    And the request header authorization is "Bearer ada" for 5th ordered request on edge
    When the 3rd ordered request is executed on edge
    And the 4th ordered request is executed on edge
    And the who-slow connection is restored
    And the helper command is run with 'until ${sys:edge.url}/_edge/nodes/who-slow link=up'
    And the 5th ordered request is executed on edge
    Then the 3rd ordered response status code is 503 on edge
    And the response header retry-after is '"1"' for 3rd ordered response on edge
    And the response payload property error.code is "ASK_AGAIN" for 3rd ordered response on edge
    And the 4th ordered response status code is 503 on edge
    And the response payload properties for 4th ordered response on edge are:
      | error.code    | OFFLINE                                                                |
      | error.message | this needs a connection: this device was not told yet who is signed in |
    And the 5th ordered response status code is 200 on edge
    And the response payload property hello is "ada" for 5th ordered response on edge

  Scenario: Nor where they change something
    Given a PUT request to /_admin/apps/who-slow-press/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact | greeter@1.0.0       |
      | scopes.main.components.greeter.embed    | false               |
      | scopes.main.components.steps.artifact   | roaming-steps@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/who-slow-press on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | http://127.0.0.1:8810 |
      | app    | who-slow-press        |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/who-slow-press/sync on edge
    And the 2nd ordered request is executed on edge
    And the who-slow-press connection hangs
    And a 3rd ordered POST request to /@who-slow-press/who-slow-press/main/steps on edge
    And the request header authorization is "Bearer ada" for 3rd ordered request on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And a 4th ordered POST request to /@who-slow-press/who-slow-press/main/steps on edge
    And the request header authorization is "Bearer ada" for 4th ordered request on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And a 5th ordered GET request to /@who-slow-press/who-slow-press/main/greeter on edge
    And the request header authorization is "Bearer ada" for 5th ordered request on edge
    When the 3rd ordered request is executed on edge
    And the 4th ordered request is executed on edge
    And the who-slow-press connection is restored
    And the helper command is run with 'until ${sys:edge.url}/_edge/nodes/who-slow-press link=up'
    And the 5th ordered request is executed on edge
    Then the 3rd ordered response status code is 503 on edge
    And the response header retry-after is '"1"' for 3rd ordered response on edge
    And the 4th ordered response status code is 503 on edge
    And the response payload property error.code is "OFFLINE" for 4th ordered response on edge
    And the 5th ordered response status code is 200 on edge
    And the response payload property hello is "ada" for 5th ordered response on edge

  Scenario: Nor is the page to sign in on what they are shown
    Given a PUT request to /_admin/apps/who-slow-page/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact       | greeter@1.0.0                                                                                                                                   |
      | scopes.main.components.greeter.embed          | false                                                                                                                                           |
      | scopes.main.components.porch.artifact         | shell@1.0.0                                                                                                                                     |
      | scopes.main.components.porch.web              | hartwell-web@1.0.0                                                                                                                              |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                                     |
      | scopes.main.components.desk.web               | hartwell-web@1.0.0                                                                                                                              |
      | scopes.main.components.desk.config.signIn     | tickets                                                                                                                                         |
      | scopes.main.components.placard.artifact       | roaming-placard@1.0.0                                                                                                                           |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Desk"},{"at":"tickets","title":"Who is there"}]                                                                          |
      | scopes.main.components.placard.config.panels  | [{"id":"home","screen":"home","slot":"main","says":"Good morning"},{"id":"enter","screen":"tickets","slot":"main","says":"Your badge, please"}] |
    And the request is executed
    And the desk web app with the following properties:
      | url                                                | http://127.0.0.1:8811/who-slow-page/main |
      | local storage.appd:who-slow-page/main/desk:session | ada                                      |
    And the "/porch" page is opened
    And within 30s the page shows "Works without a connection."
    And the who-slow-page connection hangs for 25s
    When the "/desk" page is opened
    Then within 20s the page shows "This needs a connection. It will be here when you are back."
    And the page does not show "Your badge, please"
    And within 30s the page shows "Good morning"

  Scenario: What they did with no connection is kept until it can be told whose it is
    Given a PUT request to /_admin/apps/who-later/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact | greeter@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/who-later on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | who-later       |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/who-later/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/who-later/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@who-later/who-later/main/greeter/book on edge
    And the request header authorization is "Bearer mary" for 4th ordered request on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And a 2nd ordered PUT request to /_admin/apps/who-later/composition
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | scopes.main.components.greeter.artifact    | greeter@1.0.0 |
      | scopes.main.components.greeter.config.over | ["mary"]      |
    And the 2nd ordered request is executed
    And a 5th ordered POST request to /_edge/nodes/who-later/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | true |
    And a 3rd ordered PUT request to /_admin/apps/who-later/composition
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | scopes.main.components.greeter.artifact | greeter@1.0.0 |
    And a 6th ordered POST request to /_edge/nodes/who-later/sync on edge
    And a 4th ordered GET request to /who-later/main/greeter/book
    And the request header authorization is "Bearer mary" for 4th ordered request
    When the 5th ordered request is executed on edge
    And the 3rd ordered request is executed
    And the 6th ordered request is executed on edge
    And the 4th ordered request is executed
    Then the 4th ordered response status code is 201 on edge
    And the response payload properties for 5th ordered response on edge are:
      | outbox.held    | 1 |
      | outbox.refused | 0 |
    And the response payload properties for 6th ordered response on edge are:
      | outbox.held    | 0 |
      | outbox.applied | 1 |
    And the response payload properties for 4th ordered response are:
      | signed[0] | mary      |
      | signed[1] | undefined |
