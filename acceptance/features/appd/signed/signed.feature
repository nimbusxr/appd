Feature: Somebody agrees to a request on their own device, and another device does it
  Two people meet, and neither one's device can reach the origin, or the other. One of them wants the other to do something in
  their name. Their own device asks them whether they agree, in a sentence, and signs that sentence with the one request that
  it is about. What it signed is a text. How that gets to the other device is the application's: here it is held up as a code.

  The other device is the operator's. It checks what it was handed with nobody to ask, shows the sentence to whoever holds it,
  and does that one request, once.

  Here the application has a locker for each person, which somebody else may empty only with their yes. The helper's `show` holds one
  device's screen up to the other's camera, and its `slip` the other way round.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 3m                |

  Scenario: Whoever does not agree has signed nothing
    Given a PUT request to /_admin/apps/signed-no/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0      |
      | scopes.main.components.desk.web                | guests-web@1.0.0 |
      | scopes.main.components.locker.artifact         | locker@1.0.0     |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0    |
      | scopes.main.components.greeter.config.visitors | true             |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/signed-no/main |
    And the "/desk/mine" page is opened
    And within 30s the page shows "Works without a connection."
    And the "Empty it" button is clicked
    And the page shows "Give the umbrella to whoever reads this"
    When the "Not now" button is clicked
    Then the page does not show "Give the umbrella to whoever reads this"
    And the page does not show "Hold it up"
    And the "Empty it" button is shown

  Scenario: With a yes, and with no connection, a device signs it and holds it up
    Given a PUT request to /_admin/apps/signed-yes/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0      |
      | scopes.main.components.desk.web                | guests-web@1.0.0 |
      | scopes.main.components.locker.artifact         | locker@1.0.0     |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0    |
      | scopes.main.components.greeter.config.visitors | true             |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/signed-yes/main |
    And the "/desk/mine" page is opened
    And within 30s the page shows "Works without a connection."
    And the browser is offline
    And the "Empty it" button is clicked
    And the page shows "Give the umbrella to whoever reads this"
    When the "I agree" button is clicked
    Then the page shows "Hold it up"
    And the page does not show "Give the umbrella to whoever reads this"

  Scenario: The Escape key does not agree
    Given a PUT request to /_admin/apps/signed-escape/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0      |
      | scopes.main.components.desk.web                | guests-web@1.0.0 |
      | scopes.main.components.locker.artifact         | locker@1.0.0     |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0    |
      | scopes.main.components.greeter.config.visitors | true             |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/signed-escape/main |
    And the "/desk/mine" page is opened
    And within 30s the page shows "Works without a connection."
    And the "Empty it" button is clicked
    And the "I agree" button is enabled
    When the Escape key is pressed
    Then the page does not show "Give the umbrella to whoever reads this"
    And the page does not show "Hold it up"

  Scenario: What a component lays over the screen does not come over the question
    Given a PUT request to /_admin/apps/signed-poster/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0      |
      | scopes.main.components.desk.web                | guests-web@1.0.0 |
      | scopes.main.components.locker.artifact         | locker@1.0.0     |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0    |
      | scopes.main.components.greeter.config.visitors | true             |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/signed-poster/main |
    And the "/desk/mine" page is opened
    And within 30s the page shows "Works without a connection."
    And the "Empty it" button is clicked
    And the page shows "Give the umbrella to whoever reads this"
    And a 2nd ordered PUT request to /signed-poster/main/poster
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | up | true |
    And the 2nd ordered request is executed
    And the page shows "A poster is up"
    And the page does not show "Everything is free today"
    When the "Not now" button is clicked
    Then the page shows "Everything is free today"
    And the page does not show "Hold it up"

  Scenario: A page that carries nothing of the application says why it cannot sign
    Given a PUT request to /_admin/apps/signed-page/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0    |
      | scopes.main.components.desk.web                | bare-web@1.0.0 |
      | scopes.main.components.locker.artifact         | locker@1.0.0   |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0  |
      | scopes.main.components.greeter.config.visitors | true           |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/signed-page/main |
    And the "/desk/mine" page is opened
    And the "Empty it" button is clicked
    When the "I agree" button is clicked
    Then the page shows "only a device that carries the application can do this"
    And the page does not show "Hold it up"

  Scenario: The device that reads it shows the sentence, and its component is not told it
    Given the scene command is run with 'two-devices.mjs signed-read'
    And the helper command is run with 'show http://127.0.0.1:8790/@signed-read-own/signed-read/main http://127.0.0.1:8790/@signed-read-desk/signed-read/main --as ada --to desk --for main/emptied --body locker=ada --agrees "Give the umbrella to whoever reads this" --records main/locker/ada --id signed-read-1'
    And the desk web app with the following properties:
      | url | ${sys:edge.url}/@signed-read-desk/signed-read/main |
    When the "/desk/handed/signed-read-1" page is opened
    Then the page shows "A locker with an umbrella"
    And the page shows "Give the umbrella to whoever reads this"
    And the page shows "Told: for, id, records, scope, subject"

  Scenario: What was agreed to is done with no connection, and answered
    Given the scene command is run with 'two-devices.mjs signed-done'
    And the helper command is run with 'show http://127.0.0.1:8790/@signed-done-own/signed-done/main http://127.0.0.1:8790/@signed-done-desk/signed-done/main --as ada --to desk --for main/emptied --body locker=ada --agrees "Give the umbrella to whoever reads this" --records main/locker/ada --id signed-done-1'
    And the desk web app with the following properties:
      | url | ${sys:edge.url}/@signed-done-desk/signed-done/main |
    And the "/desk/handed/signed-done-1" page is opened
    When the "Empty it" button is clicked
    Then the page shows "It is empty"
    And the page shows "Hold the answer up"

  Scenario: The answer is read by the device that asked for it, with no connection either
    Given the scene command is run with 'two-devices.mjs signed-answer'
    And the helper command is run with 'show http://127.0.0.1:8790/@signed-answer-own/signed-answer/main http://127.0.0.1:8790/@signed-answer-desk/signed-answer/main --as ada --to desk --for main/emptied --body locker=ada --agrees "Give the umbrella to whoever reads this" --records main/locker/ada --id signed-answer-1'
    And a POST request to /@signed-answer-desk/signed-answer/main/emptied on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | locker | ada |
    And the request header authorization is 'Bearer desk' for request on edge
    And the request header x-appd-presented is 'signed-answer-1' for request on edge
    And the request is executed on edge
    When the helper command is run with 'slip http://127.0.0.1:8790/@signed-answer-desk/signed-answer/main http://127.0.0.1:8790/@signed-answer-own/signed-answer/main --id signed-answer-1 --as desk --to ada'
    Then the helper command's output has the following properties:
      | shown.body.agrees      | Give the umbrella to whoever reads this |
      | read.status            | 201                                     |
      | read.body.slip.by      | signed-answer-desk                      |
      | read.body.slip.settled | false                                   |
      | read.body.slip.says    | It is empty now                         |

  @asvs:4.1.5
  Scenario: Another request than the one that was agreed to is refused
    Given the scene command is run with 'two-devices.mjs signed-more'
    And the helper command is run with 'show http://127.0.0.1:8790/@signed-more-own/signed-more/main http://127.0.0.1:8790/@signed-more-desk/signed-more/main --as ada --to desk --for main/emptied --body locker=ada --agrees "Give the umbrella to whoever reads this" --records main/locker/ada --id signed-more-1'
    And the desk web app with the following properties:
      | url | ${sys:edge.url}/@signed-more-desk/signed-more/main |
    And the "/desk/handed/signed-more-1" page is opened
    When the "Empty all of them" button is clicked
    Then the page shows "this is not what was agreed to when it was shown"
    And the "Empty it" button is shown

  @asvs:4.1.5
  Scenario: What was agreed to is done once
    Given the scene command is run with 'two-devices.mjs signed-once'
    And the helper command is run with 'show http://127.0.0.1:8790/@signed-once-own/signed-once/main http://127.0.0.1:8790/@signed-once-desk/signed-once/main --as ada --to desk --for main/emptied --body locker=ada --agrees "Give the umbrella to whoever reads this" --records main/locker/ada --id signed-once-1'
    And a POST request to /@signed-once-desk/signed-once/main/emptied on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | locker | ada |
    And the request header authorization is 'Bearer desk' for request on edge
    And the request header x-appd-presented is 'signed-once-1' for request on edge
    And the request is executed on edge
    And a 2nd ordered POST request to /@signed-once-desk/signed-once/main/emptied on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | locker | ada |
    And the request header authorization is 'Bearer desk' for 2nd ordered request on edge
    And the request header x-appd-presented is 'signed-once-1' for 2nd ordered request on edge
    When the 2nd ordered request is executed on edge
    Then the response status code is 201 on edge
    And the 2nd ordered response status code is 403 on edge
    And the response payload property error.message is "what was shown was already used: it is good for one request" for 2nd ordered response on edge

  @asvs:4.1.5 @waits
  Scenario: A yes is good for as long as its component said, and no longer
    Given the scene command is run with 'two-devices.mjs signed-old'
    When the helper command is run with 'show http://127.0.0.1:8790/@signed-old-own/signed-old/main http://127.0.0.1:8790/@signed-old-desk/signed-old/main --as ada --to desk --for main/emptied --body locker=ada --agrees "Give the umbrella to whoever reads this" --holds 1s --records main/locker/ada --later 62'
    Then the helper command's output has the following properties:
      | presented.status      | 201           |
      | shown.status          | 403           |
      | shown.body.error.code | NOT_PRESENTED |

  Scenario: Nobody can be asked for a yes that is good for a day
    Given the scene command is run with 'two-devices.mjs signed-day'
    When the helper command is run with 'show http://127.0.0.1:8790/@signed-day-own/signed-day/main http://127.0.0.1:8790/@signed-day-desk/signed-day/main --as ada --to desk --for main/emptied --body locker=ada --agrees "Give the umbrella to whoever reads this" --holds 1d --records main/locker/ada'
    Then the helper command's output has the following properties:
      | presented.status          | 400         |
      | presented.body.error.code | BAD_REQUEST |
      | shown                     | null        |
    And the helper command's output contains 'is not for how long'

  @asvs:4.1.5
  Scenario: The sentence that is shown is the one somebody said yes to
    Given the scene command is run with 'two-devices.mjs signed-other'
    When the helper command is run with 'show http://127.0.0.1:8790/@signed-other-own/signed-other/main http://127.0.0.1:8790/@signed-other-desk/signed-other/main --as ada --to desk --for main/emptied --body locker=ada --agrees "Give the umbrella to whoever reads this" --records main/locker/ada --reworded "Look at the umbrella"'
    Then the helper command's output has the following properties:
      | presented.status         | 201                                                           |
      | shown.status             | 403                                                           |
      | shown.body.error.message | the consent is not signed by the device the pass was given to |

  Scenario: What was done with no connection is the origin's once there is one, and only then settled
    Given the scene command is run with 'two-devices.mjs signed-late'
    And the helper command is run with 'show http://127.0.0.1:8790/@signed-late-own/signed-late/main http://127.0.0.1:8790/@signed-late-desk/signed-late/main --as ada --to desk --for main/emptied --body locker=ada --agrees "Give the umbrella to whoever reads this" --records main/locker/ada --id signed-late-1'
    And a POST request to /@signed-late-desk/signed-late/main/emptied on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | locker | ada |
    And the request header authorization is 'Bearer desk' for request on edge
    And the request header x-appd-presented is 'signed-late-1' for request on edge
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/signed-late-desk/link on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | up | true |
    When the 2nd ordered request is executed on edge
    Then the response payload properties for 2nd ordered response on edge are:
      | outbox.applied | 1 |
      | outbox.pending | 0 |
