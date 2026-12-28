Feature: What somebody did with no connection is theirs, also where several people use one device
  A device keeps what was done on it while the origin could not be reached, until that has decided. The app somebody uses asks
  what became of it, and says who is asking: it hears of what that person did, and of nobody else's. What everybody did there is
  for whoever looks after the device.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |

  Scenario: Each of two people on one device is told of what they did there, and nobody of both
    Given a PUT request to /_admin/apps/whose-two/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact | greeter@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/whose-two on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | whose-two       |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/whose-two/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/whose-two/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@whose-two/whose-two/main/greeter/book on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request header authorization is 'Bearer emma' for 4th ordered request on edge
    And the request header idempotency-key is 'whose-emma-1' for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /@whose-two/whose-two/main/greeter/book on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request header authorization is 'Bearer paul' for 5th ordered request on edge
    And the request header idempotency-key is 'whose-paul-1' for 5th ordered request on edge
    And the 5th ordered request is executed on edge
    And a 6th ordered GET request to /@whose-two/whose-two/main/_changes on edge
    And the request header authorization is 'Bearer emma' for 6th ordered request on edge
    And a 7th ordered GET request to /@whose-two/whose-two/main/_changes on edge
    And the request header authorization is 'Bearer paul' for 7th ordered request on edge
    And a 8th ordered GET request to /@whose-two/whose-two/main/_changes on edge
    And a 9th ordered GET request to /_edge/nodes/whose-two on edge
    When the 6th ordered request is executed on edge
    And the 7th ordered request is executed on edge
    And the 8th ordered request is executed on edge
    And the 9th ordered request is executed on edge
    Then the response payload properties for 6th ordered response on edge are:
      | changes[0].key    | whose-emma-1  |
      | changes[0].method | POST          |
      | changes[0].path   | /greeter/book |
      | changes[0].state  | pending       |
      | changes[0].body   | undefined     |
      | changes[1]        | undefined     |
    And the response payload properties for 7th ordered response on edge are:
      | changes[0].key | whose-paul-1 |
      | changes[1]     | undefined    |
    And the response payload property changes[0] is undefined for 8th ordered response on edge
    And the response payload property outbox.pending is 2 for 9th ordered response on edge

  Scenario: Whoever did it hears why the origin refused it, and what was wrong with it
    Given a PUT request to /_admin/apps/whose-refused/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact   | greeter@1.0.0           |
      | scopes.main.components.desk.artifact      | shell@1.0.0             |
      | scopes.main.components.guestbook.artifact | roaming-guestbook@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/whose-refused on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | whose-refused   |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/whose-refused/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/whose-refused/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@whose-refused/whose-refused/main/lines on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | name | E                  |
      | says | With no connection |
    And the request header authorization is 'Bearer emma' for 4th ordered request on edge
    And the request header idempotency-key is 'whose-emma-2' for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/whose-refused/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | true |
    And the 5th ordered request is executed on edge
    And a 6th ordered GET request to /@whose-refused/whose-refused/main/_changes on edge
    And the request header authorization is 'Bearer emma' for 6th ordered request on edge
    And a 7th ordered GET request to /@whose-refused/whose-refused/main/_changes on edge
    And the request header authorization is 'Bearer paul' for 7th ordered request on edge
    When the 6th ordered request is executed on edge
    And the 7th ordered request is executed on edge
    Then the response payload properties for 6th ordered response on edge are:
      | changes[0].key                      | whose-emma-2          |
      | changes[0].state                    | refused               |
      | changes[0].status                   | 422                   |
      | changes[0].reason                   | Nobody is called that |
      | changes[0].answer.error.fields.name | At least two letters  |
    And the response payload property changes[0] is undefined for 7th ordered response on edge

  Scenario: No page is handed what everybody did on the device
    Given a PUT request to /_admin/apps/whose-page/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact | greeter@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/whose-page on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | whose-page      |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/whose-page/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /_edge/nodes/whose-page/outbox on edge
    And the request header sec-fetch-site is 'same-origin' for 3rd ordered request on edge
    And a 4th ordered GET request to /_edge/nodes/whose-page/outbox on edge
    When the 3rd ordered request is executed on edge
    And the 4th ordered request is executed on edge
    Then the 3rd ordered response status code is 403 on edge
    And the response payload property error.code is "NOT_FROM_HERE" for 3rd ordered response on edge
    And the 4th ordered response status code is 200 on edge

  Scenario: Somebody who comes after them in the same browser is not told what they did there
    Given a PUT request to /_admin/apps/whose-browser/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact        | greeter@1.0.0           |
      | scopes.main.components.desk.artifact           | shell@1.0.0             |
      | scopes.main.components.desk.web                | guests-web@1.0.0        |
      | scopes.main.components.guestbook.artifact      | roaming-guestbook@1.0.0 |
      | scopes.main.components.guestbook.config.people | true                    |
    And the request is executed
    And the desk web app with the following properties:
      | url                                                | ${sys:host.url}/whose-browser/main |
      | local storage.appd:whose-browser/main/desk:session | emma                               |
    And the "/desk" page is opened
    And within 30s the page shows "Works without a connection."
    And the browser is offline
    And the "A" button is clicked
    And the "What did I do here?" button is clicked
    And the page shows "You did: /letters"
    And the "Who" field is filled with "paul"
    And the "Come in" button is clicked
    And the page shows "paul is here"
    And the page does not show "You did: /letters"
    When the "What did I do here?" button is clicked
    Then the page shows "You did:"
    And the page does not show "You did: /letters"
