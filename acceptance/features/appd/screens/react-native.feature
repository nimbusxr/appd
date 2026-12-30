@react-native
Feature: An app in React Native shows what components draw
  The same components draw the same screens in an app that is made with React Native. The app is the library's, as it is
  (examples/library/react-native): it has no word of any application in it, and a link says which one it shows.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  @android
  Scenario: An app in React Native shows a screen on Android, and what became of a press
    Given a PUT request to /_admin/apps/react-droid/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the library android app with the following properties:
      | apk        | ../examples/library/react-native/android/app/build/outputs/apk/debug/app-debug.apk |
      | device     | appd-phone                                                                         |
      | host ports | 8787                                                                               |
    And the library app is opened with the "appd-library://open?at=http://localhost:8787/react-droid/main/desk/question" link
    And the "Throw it away" button is shown in the library app
    And the "Throw it away" button is tapped in the library app
    When the "Yes" button is tapped in the library app
    Then the library app shows "The paper is gone"

  @ios
  Scenario: An app in React Native shows a screen on the iPhone, and what became of a press
    Given a PUT request to /_admin/apps/react-phone/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the library ios app with the following properties:
      | app    | ../examples/library/react-native/ios/build/app/Build/Products/Release-iphonesimulator/Library.app |
      | device | iPhone 17                                                                                         |
    And the library app is opened with the "appd-library://open?at=${sys:host.url}/react-phone/main/desk/question" link
    And the "Throw it away" button is shown in the library app
    And the "Throw it away" button is tapped in the library app
    When the "Yes" button is tapped in the library app
    Then the library app shows "The paper is gone"

  @android
  Scenario: What somebody does in an app in React Native with no connection is done on the phone, and kept
    Given a PUT request to /_admin/apps/react-off/composition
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
    And the library android app with the following properties:
      | apk        | ../examples/library/react-native/android/app/build/outputs/apk/debug/app-debug.apk |
      | device     | appd-phone                                                                         |
      | host ports | 8783                                                                               |
    And the library app is opened with the "appd-library://open?at=http://localhost:8783/react-off/main/desk/question" link
    And the "Throw it away" button is shown in the library app
    And the helper command is run with 'until /_admin/apps/react-off/embeds own.nodes.0.has>0 --within 60'
    And the react-off connection is cut off
    And the "Throw it away" button is tapped in the library app
    When the "Yes" button is tapped in the library app
    Then the library app shows "The paper is gone"
    And the library app shows "Offline. 1 change will be sent when you are back."

  @android
  Scenario: A link opens a screen in an app in React Native that is open on Android
    Given a PUT request to /_admin/apps/react-droid-link/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the library android app with the following properties:
      | apk        | ../examples/library/react-native/android/app/build/outputs/apk/debug/app-debug.apk |
      | device     | appd-phone                                                                         |
      | host ports | 8787                                                                               |
    And the library app is opened with the "appd-library://open?at=http://localhost:8787/react-droid-link/main/desk/view" link
    And the library app shows "Without that piece"
    When the library app is opened with the "appd-library://open?as=released&at=http://localhost:8787/react-droid-link/main/desk/question" link
    Then the "Throw it away" button is shown in the library app

  @ios
  Scenario: A link opens a screen in an app in React Native that is open on the iPhone
    Given a PUT request to /_admin/apps/react-phone-link/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the library ios app with the following properties:
      | app    | ../examples/library/react-native/ios/build/app/Build/Products/Release-iphonesimulator/Library.app |
      | device | iPhone 17                                                                                         |
    And the library app is opened with the "appd-library://open?at=${sys:host.url}/react-phone-link/main/desk/view" link
    And the library app shows "Without that piece"
    When the library app is opened with the "appd-library://open?as=released&at=${sys:host.url}/react-phone-link/main/desk/question" link
    Then the "Throw it away" button is shown in the library app

  @android
  Scenario: Somebody who comes back to an app in React Native that Android had ended is where they were, and not where the first link led
    Given a PUT request to /_admin/apps/react-ended/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 1m                                      |
    And the library android app with the following properties:
      | apk        | ../examples/library/react-native/android/app/build/outputs/apk/debug/app-debug.apk |
      | device     | appd-phone                                                                         |
      | host ports | 8787                                                                               |
    And the library app is opened with the "appd-library://open?at=http://localhost:8787/react-ended/main/desk/view" link
    And the library app shows "Without that piece"
    And the library app is opened with the "appd-library://open?as=released&at=http://localhost:8787/react-ended/main/desk/question" link
    And the "Throw it away" button is shown in the library app
    And the library app is sent to the background
    And the helper command is run with 'ends dev.appd.library'
    When the library app is brought back
    Then the "Throw it away" button is shown in the library app

  @android
  Scenario: What the camera of an Android phone reads in an app in React Native reaches the component that asked for it
    Given a PUT request to /_admin/apps/react-sees/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the library android app with the following properties:
      | apk         | ../examples/library/react-native/android/app/build/outputs/apk/debug/app-debug.apk |
      | device      | appd-phone                                                                         |
      | permissions | CAMERA                                                                             |
      | host ports  | 8787                                                                               |
    And the library app's camera sees demos/codes/book.png
    When the library app is opened with the "appd-library://open?at=http://localhost:8787/react-sees/main/desk/scan" link
    Then within 20s the library app shows "The camera read 9780141439587"
    And the library app shows "Hold it here"

  @ios
  Scenario: What the camera of an iPhone reads in an app in React Native reaches the component that asked for it
    Given a PUT request to /_admin/apps/react-looks/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the library ios app with the following properties:
      | app         | ../examples/library/react-native/ios/build/app/Build/Products/Release-iphonesimulator/Library.app |
      | device      | iPhone 17                                                                                         |
      | permissions | camera                                                                                            |
    And the library app's camera sees demos/codes/book.png
    When the library app is opened with the "appd-library://open?at=${sys:host.url}/react-looks/main/desk/scan" link
    Then within 20s the library app shows "The camera read 9780141439587"
    And the library app shows "Hold it here"

  @android
  Scenario: Somebody takes a thing in three dimensions in an app in React Native on Android
    Given a PUT request to /_admin/apps/react-solid/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the library android app with the following properties:
      | apk        | ../examples/library/react-native/android/app/build/outputs/apk/debug/app-debug.apk |
      | device     | appd-phone                                                                         |
      | host ports | 8787                                                                               |
    And the library app is opened with the "appd-library://open?at=http://localhost:8787/react-solid/main/desk/view" link
    And the "The left box" button is shown in the library app
    When the "The left box" button is tapped in the library app
    Then the library app shows "You took the left box"
    And the library app shows "It is the left one"
    And the library app shows "Over the left one"
    And the library app shows "Without that piece"

  @ios
  Scenario: Somebody takes a thing in three dimensions in an app in React Native on the iPhone
    Given a PUT request to /_admin/apps/react-solids/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the library ios app with the following properties:
      | app    | ../examples/library/react-native/ios/build/app/Build/Products/Release-iphonesimulator/Library.app |
      | device | iPhone 17                                                                                         |
    And the library app is opened with the "appd-library://open?at=${sys:host.url}/react-solids/main/desk/view" link
    And the "The left box" button is shown in the library app
    When the "The left box" button is tapped in the library app
    Then the library app shows "You took the left box"
    And the library app shows "It is the left one"
    And the library app shows "Over the left one"
    And the library app shows "Without that piece"
