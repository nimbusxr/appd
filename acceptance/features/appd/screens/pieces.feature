Feature: Pieces of the app's own among what a component draws
  What building blocks cannot say, an app has a piece for, by name. A component says what is in it, and nothing
  of the app changes when it says something else.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: What is chosen in a view in three dimensions stands on the screen
    Given a PUT request to /_admin/apps/piece-view/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/piece-view/main |
    And the "/desk/view" page is opened
    And the "Over the left one" element is shown
    And the Tab key is pressed
    And the Tab key is pressed
    And the "The left box" button has the focus
    When the Enter key is pressed
    Then the "It is the left one" element is shown
    And the "It is the right one" element is not shown

  Scenario: A piece of the app's own is at work only while it is shown
    Given a PUT request to /_admin/apps/piece-lamp/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/piece-lamp/main |
    And the "/desk/lamp" page is opened
    And the "The lamp burns" element is not shown
    And the "Open the door" button is clicked
    And the "The lamp burns" element is shown
    When the "Close the door" button is clicked
    Then the "The lamp burns" element is not shown

  Scenario: What an app does not know leaves the rest as it is
    Given a PUT request to /_admin/apps/piece-unknown/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0     |
      | scopes.main.components.desk.web         | plain-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0   |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/piece-unknown/main |
    When the "/desk/view" page is opened
    Then the "The right box" button is shown
    And the "The smoke" button is not shown
    And the "Without that piece" element is shown

  Scenario: An app on the web starter says which pieces it has
    Given a PUT request to /_admin/apps/piece-starter/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0      |
      | scopes.main.components.desk.web         | guests-web@1.0.0 |
      | scopes.main.components.curtain.artifact | curtain@1.0.0    |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/piece-starter/main |
    When the "/desk/view" page is opened
    Then the "The left box" button is shown
    And the "Without that piece" element is shown

  @ios
  Scenario: An app that is nothing but the starter shows a screen on the iPhone, its pieces and what became of a press
    Given a PUT request to /_admin/apps/piece-phone-starter/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-ios/build/Starter.app |
      | device | iPhone 17                  |
    And the desk app is opened with the "appd-starter://open?at=${sys:host.url}/piece-phone-starter/main/desk/view" link
    And the "The left box" button is shown in the desk app
    When the "The left box" button is tapped in the desk app
    Then the desk app shows "You took the left box"
    And the desk app shows "It is the left one"
    And the desk app shows "Without that piece"

  @ios
  Scenario: What a component answers for a thing that a finger chose stands on the iPhone
    Given a PUT request to /_admin/apps/piece-touch/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-ios/build/Plain.app |
      | device | iPhone 17                |
    And the desk app is opened with the "appd-plain://open?at=${sys:host.url}/piece-touch/main/desk/view" link
    And the "The left box" button is shown in the desk app
    When the "The left box" button is tapped in the desk app
    Then the desk app shows "You took the left box"
    And the desk app shows "It is the left one"
    And the desk app does not show "It is the right one"

  @android
  Scenario: An app that is nothing but the starter shows a screen on Android, its pieces and what became of a press
    Given a PUT request to /_admin/apps/piece-droid-starter/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-android/build/outputs/apk/debug/starter-debug.apk |
      | device     | appd-phone                                             |
      | host ports | 8787                                                   |
    And the desk app is opened with the "appd-starter://open?at=http://localhost:8787/piece-droid-starter/main/desk/view" link
    And the "The left box" button is shown in the desk app
    When the "The left box" button is tapped in the desk app
    Then the desk app shows "You took the left box"
    And the desk app shows "It is the left one"
    And the desk app shows "Without that piece"

  @android
  Scenario: A button with a name of its own is heard by that name on Android, and not by what stands on it as well
    Given a PUT request to /_admin/apps/piece-droid-named/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-android/build/outputs/apk/debug/starter-debug.apk |
      | device     | appd-phone                                             |
      | host ports | 8787                                                   |
    And the desk app is opened with the "appd-plain://open?at=http://localhost:8787/piece-droid-named/main/desk/view" link
    When the "Choose the right box" button is tapped in the desk app
    Then the desk app shows "It is the right one"

  @android
  Scenario: What a component answers for a thing that a finger chose stands on an Android phone
    Given a PUT request to /_admin/apps/piece-droid-touch/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-android/build/outputs/apk/debug/starter-debug.apk |
      | device     | appd-phone                                             |
      | host ports | 8787                                                   |
    And the desk app is opened with the "appd-plain://open?at=http://localhost:8787/piece-droid-touch/main/desk/view" link
    And the "The left box" button is shown in the desk app
    When the "The left box" button is tapped in the desk app
    Then the desk app shows "You took the left box"
    And the desk app shows "It is the left one"
    And the desk app does not show "It is the right one"
