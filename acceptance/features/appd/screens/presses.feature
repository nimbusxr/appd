Feature: What came of a press
  Whoever presses a button hears what came of it, where they pressed: it is done, or it is refused
  and why, at the field that is wrong, or this device keeps it until there is a connection. What is
  pressed second is done second. A component says why it refuses; how that looks is the page's.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A component says what is wrong with each part of what it was sent
    Given a PUT request to /_admin/apps/press-says/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0     |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /press-says/main/lines
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name | E                |
      | says | A lovely evening |
    And a 3rd ordered GET request to /press-says/main/book
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 422
    And the response payload properties for 2nd ordered response are:
      | error.code        | REFUSED               |
      | error.message     | Nobody is called that |
      | error.why         | too-short             |
      | error.fields.name | At least two letters  |
      | error.fields.says | undefined             |
    And the response payload property lines is "[]" for 3rd ordered response

  Scenario: What is wrong is said at its field, and what was typed is still there
    Given a PUT request to /_admin/apps/press-wrong/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0      |
      | scopes.main.components.desk.web           | guests-web@1.0.0 |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0  |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-wrong/main |
    And the "/desk" page is opened
    And the "Name" field is filled with "E"
    And the "Line" field is filled with "A lovely evening"
    When the "Sign" button is clicked
    Then the page shows "At least two letters"
    And the page shows "Nobody is called that"
    And the "Line" field has the value "A lovely evening"

  Scenario: What the fields of a form say is not said a second time below
    Given a PUT request to /_admin/apps/press-once/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0      |
      | scopes.main.components.desk.web           | guests-web@1.0.0 |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0  |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-once/main |
    And the "/desk" page is opened
    When the "Sign" button is clicked
    Then the page shows "This is missing"
    And the "Name" field has the aria-invalid attribute '"true"'
    And within 1s the '"name" is missing' element is not shown

  Scenario: What is done empties the form, and is on the page
    Given a PUT request to /_admin/apps/press-done/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0      |
      | scopes.main.components.desk.web           | guests-web@1.0.0 |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0  |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-done/main |
    And the "/desk" page is opened
    And the "Name" field is filled with "Emma"
    And the "Line" field is filled with "A lovely evening"
    When the "Sign" button is clicked
    Then the page shows "Thank you, Emma"
    And the "Strike out Emma" button is shown
    And the "Line" field has the value '""'

  Scenario: What is pressed after something slow is done after it
    Given a PUT request to /_admin/apps/press-order/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0      |
      | scopes.main.components.desk.web           | guests-web@1.0.0 |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0  |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-order/main |
    And the "/desk" page is opened
    When the "Slowly" button is clicked
    And the "A" button is clicked
    And the "B" button is clicked
    Then the page shows "ZAB"

  Scenario: Whoever waits longer than three seconds is told that it takes a moment, until there is an answer
    Given a PUT request to /_admin/apps/press-moment/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact       | shell@1.0.0      |
      | scopes.main.components.desk.web            | guests-web@1.0.0 |
      | scopes.main.components.guestbook.artifact  | guestbook@1.0.0  |
      | scopes.main.components.guestbook.config.ms | 8000             |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-moment/main |
    And the "/desk" page is opened
    When the "Slowly" button is clicked
    Then the page shows "One moment…"
    And within 15s the page shows "Z"
    And the page does not show "One moment…"

  Scenario: Nobody waits for what its component does aside
    Given a PUT request to /_admin/apps/press-aside/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact       | shell@1.0.0      |
      | scopes.main.components.desk.web            | guests-web@1.0.0 |
      | scopes.main.components.guestbook.artifact  | guestbook@1.0.0  |
      | scopes.main.components.guestbook.config.ms | 6000             |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-aside/main |
    And the "/desk" page is opened
    When the "Slowly, aside" button is clicked
    And the "A" button is clicked
    And the "B" button is clicked
    Then within 30s the page shows "ABY"

  Scenario: Whoever looks for something is led to it, also while something slow is being done
    Given a PUT request to /_admin/apps/press-look/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact       | shell@1.0.0      |
      | scopes.main.components.desk.web            | guests-web@1.0.0 |
      | scopes.main.components.guestbook.artifact  | guestbook@1.0.0  |
      | scopes.main.components.guestbook.config.ms | 25000            |
    And the request is executed
    And a 2nd ordered POST request to /press-look/main/lines
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name | Emma & Sons, 50% |
      | says | A lovely evening |
    And the 2nd ordered request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-look/main |
    And the "/desk" page is opened
    And the "Name" field is filled with "Emma & Sons, 50%"
    And the "Slowly" button is clicked
    When the "Find" button is clicked
    Then the "/desk/line/1" page is shown
    And the page shows "A lovely evening"

  Scenario: What was typed can be tried before it is sent, and is in no address
    Given a PUT request to /_admin/apps/press-check/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact       | shell@1.0.0      |
      | scopes.main.components.desk.web            | guests-web@1.0.0 |
      | scopes.main.components.guestbook.artifact  | guestbook@1.0.0  |
      | scopes.main.components.guestbook.config.ms | 25000            |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-check/main |
    And the "/desk" page is opened
    And the "Name" field is filled with "Emma"
    And the "Line" field is filled with "Nobody is to read this on its way"
    And the "Slowly" button is clicked
    When the "Will it do?" button is clicked
    Then the page shows "That will do: 33 letters"
    And the browser sent a QUERY request to "/lines"
    And the "Line" field has the value "Nobody is to read this on its way"

  Scenario: What is read goes with what was typed beside it
    Given a PUT request to /_admin/apps/press-read/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0      |
      | scopes.main.components.desk.web           | guests-web@1.0.0 |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0  |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-read/main |
    And the "/desk" page is opened
    And the "Line" field is filled with "Read off a badge"
    And the "Read a badge" button is clicked
    And the "Code" field is filled with "Emma"
    When the "Use code" button is clicked
    Then the page shows "Thank you, Emma"
    And the "Strike out Emma" button is shown
    And the page shows "Read off a badge"

  Scenario: Somebody who goes back finds the screen as they left it
    Given a PUT request to /_admin/apps/press-back/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0      |
      | scopes.main.components.desk.web           | guests-web@1.0.0 |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0  |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-back/main |
    And the "/desk" page is opened
    And the "black" option is chosen
    And the "Name" field is filled with "Emma"
    And the "Line" field is filled with "A lovely evening"
    And the "Sign and read it" button is clicked
    And the "/desk/line/1" page is shown
    When the browser's back button is clicked
    Then the "/desk" page is shown
    And the "black" option is selected
    And the "Strike out Emma" button is shown

  Scenario: What is pressed with no connection is kept, and is done once there is one
    Given a PUT request to /_admin/apps/press-kept/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0             |
      | scopes.main.components.desk.web           | guests-web@1.0.0        |
      | scopes.main.components.guestbook.artifact | roaming-guestbook@1.0.0 |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-kept/main |
    And the "/desk" page is opened
    And within 30s the page shows "Works without a connection."
    And the browser is offline
    And the "Name" field is filled with "Emma"
    And the "Line" field is filled with "With no connection"
    And the "Sign" button is clicked
    And within 15s the page shows "Offline. 1 change will be sent when you are back."
    When the browser is online
    Then within 30s the page shows "Thank you, Emma"
    And the "Strike out Emma" button is shown

  Scenario: What was typed can be tried with no connection too, and nothing of that is kept
    Given a PUT request to /_admin/apps/press-check-off/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0             |
      | scopes.main.components.desk.web           | guests-web@1.0.0        |
      | scopes.main.components.guestbook.artifact | roaming-guestbook@1.0.0 |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-check-off/main |
    And the "/desk" page is opened
    And within 30s the page shows "Works without a connection."
    And the browser is offline
    And the "Name" field is filled with "E"
    And the "Line" field is filled with "With no connection"
    When the "Will it do?" button is clicked
    Then the page shows "At least two letters"
    And the page shows "Offline. This device goes on working."

  Scenario: What was kept and is refused in the end is said
    Given a PUT request to /_admin/apps/press-late/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0             |
      | scopes.main.components.desk.web           | guests-web@1.0.0        |
      | scopes.main.components.guestbook.artifact | roaming-guestbook@1.0.0 |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-late/main |
    And the "/desk" page is opened
    And within 30s the page shows "Works without a connection."
    And the browser is offline
    And the "Name" field is filled with "E"
    And the "Line" field is filled with "With no connection"
    And the "Sign" button is clicked
    And within 15s the page shows "Offline. 1 change will be sent when you are back."
    When the browser is online
    Then within 30s the page shows "Nobody is called that"
    And the page shows "1 change made offline could not be applied."

  Scenario: What only the owner of a device may do is done once the device knows that it is them
    Given a PUT request to /_admin/apps/press-owner/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0      |
      | scopes.main.components.desk.web         | guests-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0    |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-owner/main |
    And the "/desk/owner" page is opened
    When the "Throw the note away" button is clicked
    Then the "The note is gone" element is shown

  Scenario: Without a yes from the owner of the device nothing is sent, and the page says why
    Given a PUT request to /_admin/apps/press-not-owner/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0      |
      | scopes.main.components.desk.web         | guests-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0    |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/press-not-owner/main |
    And the "/desk/owner" page is opened
    When the "Throw the key away" button is clicked
    Then the page shows "Only the owner of this device can do that"
    And the "Throw the key away" button is shown
