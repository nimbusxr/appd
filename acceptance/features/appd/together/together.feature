Feature: What is pressed quickly goes out together
  Over a slow line somebody taps faster than answers come. The first tap goes out at once, and what
  is tapped before its answer goes out in one request: a list, in the order it was tapped. appd does
  one after the other, each as if it had come by itself, and answers each; the screen comes once, as
  it is after the last. Each has a key of its own, and happens once however often the list is sent.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the wire fault proxy with the following properties:
      | url | http://127.0.0.1:8474 |
    And the outage command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |

  Scenario: Several changes in one request are done in their order, and the screen comes once
    Given a PUT request to /_admin/apps/together-order/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0     |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0 |
    And the request is executed
    When the outage command is run with 'send acceptance/features/appd/together/in-order.json'
    Then the outage command's output has the following properties:
      | sent.status                             | 200        |
      | sent.body.answers[0].status             | 200        |
      | sent.body.answers[0].answer.letters     | A          |
      | sent.body.answers[1].answer.letters     | AB         |
      | sent.body.answers[2].answer.letters     | ABC        |
      | sent.body.answers[3]                    | undefined  |
      | sent.body.then.screen.title             | Guest book |
      | sent.body.then.panels[2].id             | letters    |
      | sent.body.then.panels[2].blocks[0].text | ABC        |

  Scenario: One of several is refused, and the others are done
    Given a PUT request to /_admin/apps/together-refused/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0     |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0 |
    And the request is executed
    When the outage command is run with 'send acceptance/features/appd/together/one-wrong.json'
    Then the outage command's output has the following properties:
      | sent.status                                   | 200                   |
      | sent.body.answers[0].status                   | 200                   |
      | sent.body.answers[1].status                   | 422                   |
      | sent.body.answers[1].answer.error.message     | Nobody is called that |
      | sent.body.answers[1].answer.error.why         | too-short             |
      | sent.body.answers[1].answer.error.fields.name | At least two letters  |
      | sent.body.answers[2].status                   | 200                   |
      | sent.body.answers[2].answer.letters           | AB                    |

  Scenario: Sent a second time, each of them still happened once
    Given a PUT request to /_admin/apps/together-again/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0     |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /together-again/main/book
    When the outage command is run with 'send acceptance/features/appd/together/sent-again.json'
    And the 2nd ordered request is executed
    Then the outage command's output has the following properties:
      | first.body.answers[2].answer.letters               | ABC    |
      | again.body.answers[0].headers.idempotency-replayed | "true" |
      | again.body.answers[0].answer.letters               | A      |
      | again.body.answers[2].headers.idempotency-replayed | "true" |
      | again.body.answers[2].answer.letters               | ABC    |
    And the response payload property letters is "ABC" for 2nd ordered response

  Scenario: Where they take long, whoever asked hears what is done, and the rest was not begun
    Given a PUT request to /_admin/apps/together-slow/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0     |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /together-slow/_together
    And a request payload using an application/json one-slow.json resource for 2nd ordered request
    And a 3rd ordered GET request to /together-slow/main/book
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | answers[0].answer.letters | A         |
      | answers[1]                | undefined |
    And the response payload property letters is "A" for 3rd ordered response

  Scenario: What is no list of changes is refused, and nothing of it is done
    Given a PUT request to /_admin/apps/together-wrong/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0     |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /together-wrong/_together
    And a request payload using an application/json three-letters.json resource for 2nd ordered request
    And the request payload property asks[2].method is "GET" for 2nd ordered request
    And a 3rd ordered GET request to /together-wrong/main/book
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 400
    And the response payload property error.code is "BAD_LIST" for 2nd ordered response
    And the response payload property letters is '""' for 3rd ordered response

  Scenario: Whoever taps faster than the answers come has everything, in the order they tapped it
    Given a PUT request to /_admin/apps/together-line/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0      |
      | scopes.main.components.desk.web           | guests-web@1.0.0 |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0  |
    And the request is executed
    And the desk web app with the following properties:
      | url | http://127.0.0.1:8808/together-line/main |
    And the "/desk" page is opened
    And the together-line connection is slowed by 2s
    When the "A" button is clicked
    And the "B" button is clicked
    And the "C" button is clicked
    And the "A" button is clicked
    Then the browser sent a POST request to "http://127.0.0.1:8808/together-line/_together"
    And within 15s the page shows "ABCA"

  Scenario: An appd that takes one change at a time gets them one after the other
    Given a PUT request to /_admin/apps/together-older/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0      |
      | scopes.main.components.desk.web           | guests-web@1.0.0 |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0  |
    And the request is executed
    And the desk web app with the following properties:
      | url | http://127.0.0.1:8444/together-older/main |
    And the "/desk" page is opened
    When the "Slowly" button is clicked
    And the "A" button is clicked
    And the "B" button is clicked
    And the "C" button is clicked
    Then the browser sent a POST request to "http://127.0.0.1:8444/together-older/_together"
    And the page shows "ZABC"

  @isolated
  Scenario: The host dies in the middle of them, and each still happens once
    Given the own-cloud command is run with "together-died"
    And a PUT request to /_admin/apps/together-died/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact       | shell@1.0.0      |
      | scopes.main.components.desk.web            | guests-web@1.0.0 |
      | scopes.main.components.guestbook.artifact  | guestbook@1.0.0  |
      | scopes.main.components.guestbook.config.ms | 6000             |
      | scopes.main.components.steps.artifact      | two-steps@1.0.0  |
    And the request is executed
    And the desk web app with the following properties:
      | url | http://127.0.0.1:8809/together-died/main |
    And the "/desk" page is opened
    And the together-died connection is slowed by 2s
    And the "A" button is clicked
    And the "B" button is clicked
    And the "Slowly" button is clicked
    And the "C" button is clicked
    When the outage command is run with 'interrupt acceptance/features/appd/together/a-step.json --once /together-died/main/book:letters=AB'
    Then the outage command's output has the following properties:
      | killed    | true |
      | restarted | true |
    And within 60s the page shows "ABZC"

  Scenario: With no connection a device does each by itself, up to one that it cannot do
    Given a PUT request to /_admin/apps/together-off/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0             |
      | scopes.main.components.guestbook.artifact | roaming-guestbook@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/together-off on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | together-off    |
    And the request is executed on edge
    And a 2nd ordered GET request to /@together-off/together-off/main/book on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/together-off/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/together-off/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    When the outage command is run with 'send acceptance/features/appd/together/cut-off.json --to ${sys:edge.url}'
    Then the outage command's output has the following properties:
      | sent.status                                 | 200       |
      | sent.body.answers[0].status                 | 200       |
      | sent.body.answers[0].answer.letters         | A         |
      | sent.body.answers[0].headers.x-appd-offline | "true"    |
      | sent.body.answers[1].status                 | 202       |
      | sent.body.answers[1].answer.pending         | true      |
      | sent.body.answers[2].status                 | 503       |
      | sent.body.answers[2].answer.error.code      | OFFLINE   |
      | sent.body.answers[3]                        | undefined |

  Scenario: What was tapped with no connection is there at once, and once at the origin later
    Given a PUT request to /_admin/apps/together-later/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0             |
      | scopes.main.components.desk.web           | guests-web@1.0.0        |
      | scopes.main.components.guestbook.artifact | roaming-guestbook@1.0.0 |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/together-later/main |
    And the "/desk" page is opened
    And within 30s the page shows "Works without a connection."
    And the browser is offline
    And the "A" button is clicked
    And the "B" button is clicked
    And the "C" button is clicked
    And within 15s the page shows "ABC"
    When the browser is online
    And the outage command is run with 'until /together-later/main/book letters=ABC --steady 2 --within 30'
    Then the outage command's output has the following properties:
      | letters | ABC |
