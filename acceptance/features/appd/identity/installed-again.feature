Feature: Whoever installs a deleted app again is not signed in as whoever had it
  An iPhone keeps what is in its Keychain when an app is deleted. So an app that somebody deletes, to be rid of what is theirs, and installs again would
  still have them signed in, and so would the app of whoever has the phone next.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  @flutter @ios
  Scenario: Nobody is signed in to an app made with Flutter that was deleted and installed again
    Given a PUT request to /_admin/apps/again-flutter/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0   |
      | scopes.main.components.locker.artifact         | locker@1.0.0  |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0 |
      | scopes.main.components.greeter.config.visitors | true          |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-flutter/build/ios/iphonesimulator/Runner.app |
      | device | iPhone 17                                         |
    And the desk app is opened with the "appd-flutter://open?at=${sys:host.url}/again-flutter/main/desk/mine" link
    And the "I am Ada" button is tapped in the desk app
    And the desk app shows "This is the locker of ada"
    And the desk app is restarted
    And the desk app is opened with the "appd-flutter://open?at=${sys:host.url}/again-flutter/main/desk/mine" link
    And the desk app shows "This is the locker of ada"
    When the helper command is run with "again dev.appd.flutter.starter again-flutter"
    And the helper command's exit code is 0
    And the desk app is opened with the "appd-flutter://open?at=${sys:host.url}/again-flutter/main/desk/mine" link
    Then the desk app shows "This is the locker of visitor"
    And the desk app does not show "This is the locker of ada"

  @react-native @ios
  Scenario: Nobody is signed in to an app made with React Native that was deleted and installed again
    Given a PUT request to /_admin/apps/again-react/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0   |
      | scopes.main.components.locker.artifact         | locker@1.0.0  |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0 |
      | scopes.main.components.greeter.config.visitors | true          |
    And the request is executed
    And the library ios app with the following properties:
      | app    | ../examples/library/react-native/ios/build/app/Build/Products/Release-iphonesimulator/Library.app |
      | device | iPhone 17                                                                                         |
    And the library app is opened with the "appd-library://open?at=${sys:host.url}/again-react/main/desk/mine" link
    And the "I am Ada" button is tapped in the library app
    And the library app shows "This is the locker of ada"
    And the library app is restarted
    And the library app is opened with the "appd-library://open?at=${sys:host.url}/again-react/main/desk/mine" link
    And the library app shows "This is the locker of ada"
    When the helper command is run with "again dev.appd.library again-react"
    And the helper command's exit code is 0
    And the library app is opened with the "appd-library://open?at=${sys:host.url}/again-react/main/desk/mine" link
    Then the library app shows "This is the locker of visitor"
    And the library app does not show "This is the locker of ada"
