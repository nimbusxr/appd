Feature: What goes along with a finger
  A component says beforehand what follows a finger, or how far somebody scrolled, and where it comes to rest.
  The page does it while the finger moves, and asks nobody. Whoever does not drag has a button for each place
  where it can rest.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: What lies over the screen is dragged away
    Given a PUT request to /_admin/apps/follow-sheet/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/follow-sheet/main |
    And the "/desk/sheet" page is opened
    And the "Open" button is clicked
    And the "Pull here" element is shown
    When the "Pull here" element is dragged onto the "Down to here" element
    Then within 2s the "Pull here" element is not shown
    And the "Open" button has the focus

  Scenario: Without a connection it opens and closes as well
    Given a PUT request to /_admin/apps/follow-away/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/follow-away/main |
    And the "/desk/sheet" page is opened
    And the "Open" element is shown
    And the browser is offline
    And the "Open" button is clicked
    And the "Pull here" element is shown
    When the Escape key is pressed
    Then within 2s the "Pull here" element is not shown
    And the "Open" button has the focus

  Scenario: What lies over a screen goes with it
    Given a PUT request to /_admin/apps/follow-leaves/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/follow-leaves/main |
    And the "/desk/leaf/1" page is opened
    And the "Open" button is clicked
    And the "It lies over the leaf" element is shown
    When the "To the next leaf" link is clicked
    Then the "/desk/leaf/2" page is shown
    And the "Leaf 2" element is shown
    And the "It lies over the leaf" element is not shown

  @ios
  Scenario: What lies over a screen goes with it on the iPhone
    Given a PUT request to /_admin/apps/follow-leaves-phone/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-ios/build/Plain.app |
      | device | iPhone 17                |
    And the desk app is opened with the "appd-plain://open?at=${sys:host.url}/follow-leaves-phone/main/desk/leaf/1" link
    And the "Open" button is tapped in the desk app
    And the desk app shows "It lies over the leaf"
    When the "To the next leaf" button is tapped in the desk app
    Then the desk app shows "Leaf 2"
    And the desk app does not show "It lies over the leaf"

  Scenario: A question that has no way around it stays until it is answered
    Given a PUT request to /_admin/apps/follow-question/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/follow-question/main |
    And the "/desk/question" page is opened
    And the "Throw it away" button is clicked
    And the "Is it to go?" element is shown
    When the Escape key is pressed
    Then the "Is it to go?" element is shown
    And the "Yes" button has the focus

  Scenario: What is swiped away is done once it rests there
    Given a PUT request to /_admin/apps/follow-row/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/follow-row/main |
    And the "/desk/rows" page is opened
    When the "The light one" element is dragged onto the "Out here with the light one" element
    Then the page shows "The light one is gone"

  Scenario: What is swiped away and refused comes back
    Given a PUT request to /_admin/apps/follow-refused/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/follow-refused/main |
    And the "/desk/rows" page is opened
    When the "The heavy one" element is dragged onto the "Out here with the heavy one" element
    Then the page shows "It is too heavy"
    And the "The heavy one" element is shown

  Scenario: Whoever does not drag has a button that does the same
    Given a PUT request to /_admin/apps/follow-keys/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/follow-keys/main |
    And the "/desk/rows" page is opened
    And the "The light one" element is shown
    And the Tab key is pressed
    And the "Take the light one away" button has the focus
    When the Enter key is pressed
    Then the page shows "The light one is gone"

  Scenario: What says how it looks with the focus looks so while something in it has it
    Given a PUT request to /_admin/apps/follow-focus/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/follow-focus/main |
    And the "/desk/long" page is opened
    And the "Line 1" element is shown
    And the "Shortcuts" element is not shown
    When the Tab key is pressed
    Then the "The first lines" button has the focus
    And the "Shortcuts" element is shown

  Scenario: Whoever has a mouse and does not drag is shown a button that does the same
    Given a PUT request to /_admin/apps/follow-mouse/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/follow-mouse/main |
    And the "/desk/corner" page is opened
    And the pointer is moved over "The old one"
    When the "Take the old one away" button is clicked
    Then the page shows "The old one is gone"

  Scenario: Where a component shows a button of its own, the page has no second one of that name
    Given a PUT request to /_admin/apps/follow-one/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/follow-one/main |
    And the "/desk/corner" page is opened
    When the pointer is moved over "The old one"
    Then the page shows 1 "Take the old one away" button

  Scenario: A row that is scrolled to its end says that it is there
    Given a PUT request to /_admin/apps/follow-cards/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/follow-cards/main |
    And the "/desk/cards" page is opened
    And the page shows "At the beginning"
    When the "Card 5" element is dragged onto the "Card 1" element
    Then the page shows "At the end"
    And the page does not show "At the beginning"

  Scenario: One in a row says that it is cut off until all of it is in sight
    Given a PUT request to /_admin/apps/follow-sight/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/follow-sight/main |
    And the "/desk/cards" page is opened
    And the page shows "Card 6 is cut off"
    When the "Card 5" element is dragged onto the "Card 1" element
    Then the page does not show "Card 6 is cut off"

  Scenario: A row with room for all is neither at its beginning nor at its end
    Given a PUT request to /_admin/apps/follow-fits/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url      | ${sys:host.url}/follow-fits/main |
      | viewport | 2000x800                         |
    When the "/desk/cards" page is opened
    Then the page shows "Card 8"
    And the page does not show "At the beginning"
    And the page does not show "At the end"

  Scenario: A heading that stays is seen once the page is scrolled
    Given a PUT request to /_admin/apps/follow-long/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/follow-long/main |
    And the "/desk/long" page is opened
    And the page shows "Line 60"
    And the "Still here" element is not shown
    When the page is scrolled to the bottom
    Then the "Still here" element is shown

  @android
  Scenario: A heading that stays is there on Android after many rows went by
    Given a PUT request to /_admin/apps/follow-long-droid/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-android/build/outputs/apk/debug/starter-debug.apk |
      | device     | appd-phone                                             |
      | host ports | 8787                                                   |
    And the desk app is opened with the "appd-plain://open?at=http://localhost:8787/follow-long-droid/main/desk/long" link
    And the desk app shows "Line 3"
    When the "Line 55" element is scrolled into view in the desk app
    Then the desk app shows "Still here"

  Scenario: One slides along a line by keys, and reads each point whole
    Given a PUT request to /_admin/apps/follow-days/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/follow-days/main |
    And the "/desk/days" page is opened
    And the page shows "7 on Sunday"
    And the Tab key is pressed
    When the ArrowLeft key is pressed
    Then the page shows "6 on Saturday"
    And the page does not show "7 on Sunday"
