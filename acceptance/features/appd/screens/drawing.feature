Feature: What is on a screen changes with what somebody chose, and with what its component says
  A component answers with the whole drawing each time. The page changes what is another, and leaves alone what is as
  it was. What there is afterwards is what a page has that was opened just then.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A card that can be pressed is called by what is written on it now
    Given a PUT request to /_admin/apps/drawing-card/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact       | shell@1.0.0      |
      | scopes.main.components.desk.web            | plain-web@1.0.0  |
      | scopes.main.components.blackboard.artifact | blackboard@1.0.0 |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/drawing-card/main |
    And the "/desk/board" page is opened
    And the "Two and two is four" button is shown
    When the "Another one" button is clicked
    Then the "Three and three is six" button is shown
    And the "Two and two is four" button is not shown

  Scenario: What an app has no part for goes from the screen
    Given a PUT request to /_admin/apps/drawing-part/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact       | shell@1.0.0      |
      | scopes.main.components.desk.web            | plain-web@1.0.0  |
      | scopes.main.components.blackboard.artifact | blackboard@1.0.0 |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/drawing-part/main |
    And the "/desk/board" page is opened
    And the page shows "Written with chalk"
    When the "Wipe it" button is clicked
    Then the page shows "Wiped"
    And the page does not show "Written with chalk"

  Scenario: One of several is chosen with the arrows of a keyboard
    Given a PUT request to /_admin/apps/drawing-shelf/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/drawing-shelf/main |
    And the "/desk/shelf" page is opened
    And the "The middle shelf" option is selected
    And the Tab key is pressed
    And the "The middle shelf" option has the focus
    When the ArrowDown key is pressed
    Then the "The lowest shelf" option is selected
    And the "The lowest shelf" option has the focus
    And the "The middle shelf" option is not selected
    And the page shows "It goes on the lowest one"

  Scenario: After the last of several comes the first
    Given a PUT request to /_admin/apps/drawing-shelves/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/drawing-shelves/main |
    And the "/desk/shelf" page is opened
    And the "The lowest shelf" option is chosen
    When the ArrowRight key is pressed
    Then the "The top shelf" option is selected
    And the page shows "It goes on the top one"

  Scenario: The Tab key goes on from all of several at once
    Given a PUT request to /_admin/apps/drawing-shelf-on/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/drawing-shelf-on/main |
    And the "/desk/shelf" page is opened
    And the page shows "The middle shelf"
    And the Tab key is pressed
    And the "The middle shelf" option has the focus
    When the Tab key is pressed
    Then the "Put it there" button has the focus
    And the "The middle shelf" option is selected

  @ios
  Scenario: A button on a card that is a button itself is found by its name on the iPhone, and does what it says
    Given a PUT request to /_admin/apps/drawing-card/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-ios/build/Plain.app |
      | device | iPhone 17                |
    And the desk app is opened with the "appd-plain://open?at=${sys:host.url}/drawing-card/main/desk/card" link
    And the "Emma, on a shelf" button is shown in the desk app
    When the "Save" button is tapped in the desk app
    Then the desk app shows "It is saved"
    And the desk app does not show "It is open"

  Scenario: An input begins with what its component said for it
    Given a PUT request to /_admin/apps/drawing-book/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/drawing-book/main |
    When the "/desk/book" page is opened
    Then the "Title" field has the value "Emma"
    And the "Place" field has the value "The middle shelf"

  Scenario: What somebody typed stays when the component says again what the input begins with
    Given a PUT request to /_admin/apps/drawing-book-typed/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/drawing-book-typed/main |
    And the "/desk/book" page is opened
    And the "Title" field is filled with "Persuasion"
    When the "Throw the slip away" button is clicked
    Then the page shows "The slip is gone"
    And the "Title" field has the value "Persuasion"
