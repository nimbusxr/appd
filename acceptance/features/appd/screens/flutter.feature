@flutter
Feature: A Flutter app shows what components draw
  The same components draw the same screens in an app that is made with Flutter. The app has nothing of them in it: it
  is the starter, a camera, a view in three dimensions, and a node that goes on when the connection is gone.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  @android
  Scenario: An app that is nothing but the starter in Flutter shows a screen on Android, its pieces and what became of a press
    Given a PUT request to /_admin/apps/flutter-droid/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-flutter/build/app/outputs/flutter-apk/app-debug.apk |
      | device     | appd-phone                                               |
      | host ports | 8787                                                     |
    And the desk app is opened with the "appd-flutter://open?at=http://localhost:8787/flutter-droid/main/desk/view" link
    And the "The left box" button is shown in the desk app
    When the "The left box" button is tapped in the desk app
    Then the desk app shows "You took the left box"
    And the desk app shows "It is the left one"
    And the desk app shows "Without that piece"

  @ios
  Scenario: An app that is nothing but the starter in Flutter shows a screen on the iPhone, its pieces and what became of a press
    Given a PUT request to /_admin/apps/flutter-phone/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-flutter/build/ios/iphonesimulator/Runner.app |
      | device | iPhone 17                                         |
    And the desk app is opened with the "appd-flutter://open?at=${sys:host.url}/flutter-phone/main/desk/view" link
    And the "The left box" button is shown in the desk app
    When the "The left box" button is tapped in the desk app
    Then the desk app shows "You took the left box"
    And the desk app shows "It is the left one"
    And the desk app shows "Without that piece"

  @android
  Scenario: What the camera of an Android phone reads in a Flutter app reaches the component that asked for it
    Given a PUT request to /_admin/apps/flutter-droid-scan/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk android app with the following properties:
      | apk         | test-flutter/build/app/outputs/flutter-apk/app-debug.apk |
      | device      | appd-phone                                               |
      | host ports  | 8787                                                     |
      | permissions | CAMERA                                                   |
    And the desk app's camera sees demos/codes/book.png
    When the desk app is opened with the "appd-flutter://open?at=http://localhost:8787/flutter-droid-scan/main/desk/scan" link
    Then within 20s the desk app shows "The camera read 9780141439587"
    And the desk app shows "Hold it here"

  @ios
  Scenario: What the camera of an iPhone reads in a Flutter app reaches the component that asked for it
    Given a PUT request to /_admin/apps/flutter-phone-scan/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk ios app with the following properties:
      | app         | test-flutter/build/ios/iphonesimulator/Runner.app |
      | device      | iPhone 17                                         |
      | permissions | camera                                            |
    And the desk app's camera sees demos/codes/book.png
    When the desk app is opened with the "appd-flutter://open?at=${sys:host.url}/flutter-phone-scan/main/desk/scan" link
    Then within 20s the desk app shows "The camera read 9780141439587"
    And the desk app shows "Hold it here"

  @android
  Scenario: What somebody does in a Flutter app with no connection is done on the phone, and kept
    Given a PUT request to /_admin/apps/flutter-off/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the wire fault proxy with the following properties:
      | url | http://127.0.0.1:8474 |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |
    And the desk android app with the following properties:
      | apk        | test-flutter/build/app/outputs/flutter-apk/app-debug.apk |
      | device     | appd-phone                                               |
      | host ports | 8784                                                     |
    And the desk app is opened with the "appd-flutter://open?at=http://localhost:8784/flutter-off/main/desk/question" link
    And the "Throw it away" button is shown in the desk app
    And the helper command is run with 'until /_admin/apps/flutter-off/embeds own.nodes.0.has>0 --within 60'
    And the flutter-off connection is cut off
    And the "Throw it away" button is tapped in the desk app
    When the "Yes" button is tapped in the desk app
    Then the desk app shows "The paper is gone"
    And the desk app shows "Offline. 1 change will be sent when you are back."

  @android
  Scenario: A link opens a screen in a Flutter app that is open on Android, and the way back leads to where somebody was
    Given a PUT request to /_admin/apps/flutter-droid-link/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-flutter/build/app/outputs/flutter-apk/app-debug.apk |
      | device     | appd-phone                                               |
      | host ports | 8787                                                     |
    And the desk app is opened with the "appd-flutter://open?at=http://localhost:8787/flutter-droid-link/main/desk/view" link
    And the "The left box" button is shown in the desk app
    When the desk app is opened with the "appd-flutter://open?as=released&at=http://localhost:8787/flutter-droid-link/main/desk/question" link
    And the "Throw it away" button is shown in the desk app
    And the "Back" button is tapped in the desk app
    Then the "The left box" button is shown in the desk app
    And the desk app does not show "Throw it away"

  @ios
  Scenario: A link opens a screen in a Flutter app that is open on the iPhone, and the way back leads to where somebody was
    Given a PUT request to /_admin/apps/flutter-phone-link/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-flutter/build/ios/iphonesimulator/Runner.app |
      | device | iPhone 17                                         |
    And the desk app is opened with the "appd-flutter://open?at=${sys:host.url}/flutter-phone-link/main/desk/view" link
    And the "The left box" button is shown in the desk app
    When the desk app is opened with the "appd-flutter://open?as=released&at=${sys:host.url}/flutter-phone-link/main/desk/question" link
    And the "Throw it away" button is shown in the desk app
    And the "Back" button is tapped in the desk app
    Then the "The left box" button is shown in the desk app
    And the desk app does not show "Throw it away"

  @android
  Scenario: Somebody who comes back to a Flutter app that Android had ended is where they were, and not where the first link led
    Given a PUT request to /_admin/apps/flutter-ended/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 1m                                      |
    And the desk android app with the following properties:
      | apk        | test-flutter/build/app/outputs/flutter-apk/app-debug.apk |
      | device     | appd-phone                                               |
      | host ports | 8787                                                     |
    And the desk app is opened with the "appd-flutter://open?at=http://localhost:8787/flutter-ended/main/desk/view" link
    And the "The left box" button is shown in the desk app
    And the desk app is opened with the "appd-flutter://open?as=released&at=http://localhost:8787/flutter-ended/main/desk/question" link
    And the "Throw it away" button is shown in the desk app
    And the desk app is sent to the background
    And the helper command is run with 'ends dev.appd.flutter.starter'
    When the desk app is brought back
    Then the "Throw it away" button is shown in the desk app
