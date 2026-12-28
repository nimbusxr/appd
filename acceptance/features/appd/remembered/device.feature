Feature: What an app on a phone says again is what it would have said
  An app works out its pages by itself while it has no connection. What a component said there is said again too, as at
  the origin: once all that it had asked was asked again, for whoever looks now. A phone has little room, and may be
  lent to somebody, so an app remembers for one person only: nothing of theirs is left once somebody else looks, or they
  sign out.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  @ios
  Scenario: With no connection, nobody is shown what the last person on this phone was told
    Given a PUT request to /_admin/apps/again-each/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
      | scopes.main.components.greeter.artifact | greeter@1.0.0 |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | ../examples/omnichannel/ios/build/Hartwell.app |
      | device | iPhone 17                                      |
    And the phone service with the following properties:
      | url | http://127.0.0.1:8771 |
    And the desk app is opened with the "appd-screen://open?at=${sys:host.url}/again-each/main/desk/question&session=ada&edge=8771" link
    And the "Throw it away" button is shown in the desk app
    And the helper command is run with "until http://127.0.0.1:8771/_edge/nodes/again-each-127-0-0-1-8787 code.kept=3"
    And a POST request to /_edge/nodes/again-each-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for request on phone
    And the request payload properties for request on phone are:
      | up | false |
    And the request is executed on phone
    And a 2nd ordered GET request to /@again-each-127-0-0-1-8787/again-each/main/greeter/door on phone
    And the request header authorization is "Bearer ada" for 2nd ordered request on phone
    And the 2nd ordered request is executed on phone
    And the helper command is run with 'until http://127.0.0.1:8771/_edge/nodes/again-each-127-0-0-1-8787 "remembers.answers>0"'
    And a 3rd ordered GET request to /@again-each-127-0-0-1-8787/again-each/main/greeter/door on phone
    And the request header authorization is "Bearer grace" for 3rd ordered request on phone
    And a 4th ordered GET request to /@again-each-127-0-0-1-8787/again-each/main/greeter/door on phone
    When the 3rd ordered request is executed on phone
    And the 4th ordered request is executed on phone
    Then the response payload property hello is "ada" for 2nd ordered response on phone
    And the response payload property hello is "grace" for 3rd ordered response on phone
    And the response payload property hello is null for 4th ordered response on phone

  @ios
  Scenario: Nothing that somebody was told is left in the app's memory once they have signed out
    Given a PUT request to /_admin/apps/again-left/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
      | scopes.main.components.greeter.artifact | greeter@1.0.0 |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | ../examples/omnichannel/ios/build/Hartwell.app |
      | device | iPhone 17                                      |
    And the phone service with the following properties:
      | url | http://127.0.0.1:8772 |
    And the desk app is opened with the "appd-screen://open?at=${sys:host.url}/again-left/main/desk/question&session=ada&edge=8772" link
    And the "Throw it away" button is shown in the desk app
    And the helper command is run with "until http://127.0.0.1:8772/_edge/nodes/again-left-127-0-0-1-8787 code.kept=3"
    And a POST request to /_edge/nodes/again-left-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for request on phone
    And the request payload properties for request on phone are:
      | up | false |
    And the request is executed on phone
    And a 2nd ordered GET request to /@again-left-127-0-0-1-8787/again-left/main/greeter/card on phone
    And the request header authorization is "Bearer ada" for 2nd ordered request on phone
    And the 2nd ordered request is executed on phone
    And the helper command is run with 'until http://127.0.0.1:8772/_edge/nodes/again-left-127-0-0-1-8787 "remembers.answers>0"'
    And a 3rd ordered POST request to /_edge/nodes/again-left-127-0-0-1-8787/leave on phone
    And a 4th ordered GET request to /_edge/nodes/again-left-127-0-0-1-8787 on phone
    When the 3rd ordered request is executed on phone
    And the 4th ordered request is executed on phone
    Then the response payload properties for 4th ordered response on phone are:
      | remembers.answers | 0 |
      | remembers.bytes   | 0 |

  @ios
  Scenario: A condition that stops holding with no connection is noticed with the next look
    Given a PUT request to /_admin/apps/again-tide/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0         |
      | scopes.main.components.curtain.artifact   | curtain@1.0.0       |
      | scopes.main.components.high-tide.artifact | doorkeeper@1.0.0    |
      | scopes.main.components.board.artifact     | roaming-board@1.0.0 |
      | scopes.main.components.board.when         | ["high-tide"]       |
    And the request is executed
    And a 2nd ordered PUT request to /again-tide/main/high-tide
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | on | true |
    And the 2nd ordered request is executed
    And the helper command is run with "until /again-tide/main/board/about error=undefined --within 20"
    And the desk ios app with the following properties:
      | app    | ../examples/omnichannel/ios/build/Hartwell.app |
      | device | iPhone 17                                      |
    And the phone service with the following properties:
      | url | http://127.0.0.1:8773 |
    And the desk app is opened with the "appd-screen://open?at=${sys:host.url}/again-tide/main/desk/question&edge=8773" link
    And the "Throw it away" button is shown in the desk app
    And the helper command is run with "until http://127.0.0.1:8773/_edge/nodes/again-tide-127-0-0-1-8787 code.kept=4"
    And a GET request to /@again-tide-127-0-0-1-8787/again-tide/main/high-tide on phone
    And the request is executed on phone
    And a 2nd ordered POST request to /_edge/nodes/again-tide-127-0-0-1-8787/sync on phone
    And the 2nd ordered request is executed on phone
    And a 3rd ordered POST request to /_edge/nodes/again-tide-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for 3rd ordered request on phone
    And the request payload properties for 3rd ordered request on phone are:
      | up | false |
    And the 3rd ordered request is executed on phone
    And a 4th ordered GET request to /@again-tide-127-0-0-1-8787/again-tide/main/board/about on phone
    And the 4th ordered request is executed on phone
    And a 5th ordered PUT request to /@again-tide-127-0-0-1-8787/again-tide/main/high-tide on phone
    And a request payload using an application/json empty content template for 5th ordered request on phone
    And the request payload properties for 5th ordered request on phone are:
      | on | false |
    And the request header idempotency-key is "again-tide-1" for 5th ordered request on phone
    And a 6th ordered GET request to /@again-tide-127-0-0-1-8787/again-tide/main/board/about on phone
    When the 5th ordered request is executed on phone
    And the 6th ordered request is executed on phone
    Then the response payload property about is "a board anyone pins to" for 4th ordered response on phone
    And the 6th ordered response status code is 403 on phone
    And the response payload property error.code is "NOT_ALLOWED" for 6th ordered response on phone
