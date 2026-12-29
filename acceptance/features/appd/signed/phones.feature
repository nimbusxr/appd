Feature: A phone asks before it signs something for somebody
  What signed.feature shows in a browser holds in an app on a phone too, whatever it is made with. Each of these apps is nothing but the starter
  that comes with appd, and knows nothing of the lockers.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  @ios
  Scenario: With a yes it is signed and held up on an iPhone
    Given a PUT request to /_admin/apps/signed-iphone/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0   |
      | scopes.main.components.locker.artifact         | locker@1.0.0  |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0 |
      | scopes.main.components.greeter.config.visitors | true          |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-ios/build/Starter.app |
      | device | iPhone 17                  |
    And the desk app is opened with the "appd-starter://open?at=${sys:host.url}/signed-iphone/main/desk/mine" link
    And the "Empty it" button is tapped in the desk app
    And the desk app shows "Give the umbrella to whoever reads this"
    When the "I agree" button is tapped in the desk app
    Then the desk app shows "Hold it up"
    And the desk app does not show "Give the umbrella to whoever reads this"

  @ios
  Scenario: What a component lays over the screen waits behind the question on an iPhone
    Given a PUT request to /_admin/apps/signed-over-iphone/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0   |
      | scopes.main.components.locker.artifact         | locker@1.0.0  |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0 |
      | scopes.main.components.greeter.config.visitors | true          |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-ios/build/Starter.app |
      | device | iPhone 17                  |
    And the desk app is opened with the "appd-starter://open?at=${sys:host.url}/signed-over-iphone/main/desk/mine" link
    And the "Empty it" button is tapped in the desk app
    And the desk app shows "Give the umbrella to whoever reads this"
    And a 2nd ordered PUT request to /signed-over-iphone/main/poster
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | up | true |
    And the 2nd ordered request is executed
    When the "Not now" button is tapped in the desk app
    Then the desk app shows "Everything is free today"
    And the desk app does not show "Hold it up"

  @android
  Scenario: With a yes it is signed and held up on an Android phone
    Given a PUT request to /_admin/apps/signed-android/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0   |
      | scopes.main.components.locker.artifact         | locker@1.0.0  |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0 |
      | scopes.main.components.greeter.config.visitors | true          |
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-android/build/outputs/apk/debug/starter-debug.apk |
      | device     | appd-phone                                             |
      | host ports | 8787                                                   |
    And the desk app is opened with the "appd-starter://open?at=http://localhost:8787/signed-android/main/desk/mine" link
    And the "Empty it" button is tapped in the desk app
    And the desk app shows "Give the umbrella to whoever reads this"
    When the "I agree" button is tapped in the desk app
    Then the desk app shows "Hold it up"
    And the desk app does not show "Give the umbrella to whoever reads this"

  @android
  Scenario: What a component lays over the screen waits behind the question on an Android phone
    Given a PUT request to /_admin/apps/signed-over-android/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0   |
      | scopes.main.components.locker.artifact         | locker@1.0.0  |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0 |
      | scopes.main.components.greeter.config.visitors | true          |
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-android/build/outputs/apk/debug/starter-debug.apk |
      | device     | appd-phone                                             |
      | host ports | 8787                                                   |
    And the desk app is opened with the "appd-starter://open?at=http://localhost:8787/signed-over-android/main/desk/mine" link
    And the "Empty it" button is tapped in the desk app
    And the desk app shows "Give the umbrella to whoever reads this"
    And a 2nd ordered PUT request to /signed-over-android/main/poster
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | up | true |
    And the 2nd ordered request is executed
    When the "Not now" button is tapped in the desk app
    Then the desk app shows "Everything is free today"
    And the desk app does not show "Hold it up"

  @flutter @android
  Scenario: With a yes it is signed and held up on an Android phone, in an app made with Flutter
    Given a PUT request to /_admin/apps/signed-flutter-android/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0   |
      | scopes.main.components.locker.artifact         | locker@1.0.0  |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0 |
      | scopes.main.components.greeter.config.visitors | true          |
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-flutter/build/app/outputs/flutter-apk/app-debug.apk |
      | device     | appd-phone                                               |
      | host ports | 8787                                                     |
    And the desk app is opened with the "appd-flutter://open?at=http://localhost:8787/signed-flutter-android/main/desk/mine" link
    And the "Empty it" button is tapped in the desk app
    And the desk app shows "Give the umbrella to whoever reads this"
    When the "I agree" button is tapped in the desk app
    Then the desk app shows "Hold it up"
    And the desk app does not show "Give the umbrella to whoever reads this"

  @flutter @android
  Scenario: What a component lays over the screen waits behind the question on an Android phone, in an app made with Flutter
    Given a PUT request to /_admin/apps/signed-over-flutter-android/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0   |
      | scopes.main.components.locker.artifact         | locker@1.0.0  |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0 |
      | scopes.main.components.greeter.config.visitors | true          |
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-flutter/build/app/outputs/flutter-apk/app-debug.apk |
      | device     | appd-phone                                               |
      | host ports | 8787                                                     |
    And the desk app is opened with the "appd-flutter://open?at=http://localhost:8787/signed-over-flutter-android/main/desk/mine" link
    And the "Empty it" button is tapped in the desk app
    And the desk app shows "Give the umbrella to whoever reads this"
    And a 2nd ordered PUT request to /signed-over-flutter-android/main/poster
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | up | true |
    And the 2nd ordered request is executed
    When the "Not now" button is tapped in the desk app
    Then the desk app shows "Everything is free today"
    And the desk app does not show "Hold it up"

  @flutter @ios
  Scenario: With a yes it is signed and held up on an iPhone, in an app made with Flutter
    Given a PUT request to /_admin/apps/signed-flutter-iphone/composition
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
    And the desk app is opened with the "appd-flutter://open?at=${sys:host.url}/signed-flutter-iphone/main/desk/mine" link
    And the "Empty it" button is tapped in the desk app
    And the desk app shows "Give the umbrella to whoever reads this"
    When the "I agree" button is tapped in the desk app
    Then the desk app shows "Hold it up"
    And the desk app does not show "Give the umbrella to whoever reads this"

  @flutter @ios
  Scenario: What a component lays over the screen waits behind the question on an iPhone, in an app made with Flutter
    Given a PUT request to /_admin/apps/signed-over-flutter-iphone/composition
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
    And the desk app is opened with the "appd-flutter://open?at=${sys:host.url}/signed-over-flutter-iphone/main/desk/mine" link
    And the "Empty it" button is tapped in the desk app
    And the desk app shows "Give the umbrella to whoever reads this"
    And a 2nd ordered PUT request to /signed-over-flutter-iphone/main/poster
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | up | true |
    And the 2nd ordered request is executed
    When the "Not now" button is tapped in the desk app
    Then the desk app shows "Everything is free today"
    And the desk app does not show "Hold it up"

  @react-native @android
  Scenario: With a yes it is signed and held up on an Android phone, in an app made with React Native
    Given a PUT request to /_admin/apps/signed-react-android/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0   |
      | scopes.main.components.locker.artifact         | locker@1.0.0  |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0 |
      | scopes.main.components.greeter.config.visitors | true          |
    And the request is executed
    And the library android app with the following properties:
      | apk        | ../examples/library/react-native/android/app/build/outputs/apk/debug/app-debug.apk |
      | device     | appd-phone                                                                         |
      | host ports | 8787                                                                               |
    And the library app is opened with the "appd-library://open?at=http://localhost:8787/signed-react-android/main/desk/mine" link
    And the "Empty it" button is tapped in the library app
    And the library app shows "Give the umbrella to whoever reads this"
    When the "I AGREE" button is tapped in the library app
    Then the library app shows "Hold it up"
    And the library app does not show "Give the umbrella to whoever reads this"

  @react-native @android
  Scenario: What a component lays over the screen waits behind the question on an Android phone, in an app made with React Native
    Given a PUT request to /_admin/apps/signed-over-react-android/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0   |
      | scopes.main.components.locker.artifact         | locker@1.0.0  |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0 |
      | scopes.main.components.greeter.config.visitors | true          |
    And the request is executed
    And the library android app with the following properties:
      | apk        | ../examples/library/react-native/android/app/build/outputs/apk/debug/app-debug.apk |
      | device     | appd-phone                                                                         |
      | host ports | 8787                                                                               |
    And the library app is opened with the "appd-library://open?at=http://localhost:8787/signed-over-react-android/main/desk/mine" link
    And the "Empty it" button is tapped in the library app
    And the library app shows "Give the umbrella to whoever reads this"
    And a 2nd ordered PUT request to /signed-over-react-android/main/poster
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | up | true |
    And the 2nd ordered request is executed
    When the "NOT NOW" button is tapped in the library app
    Then the library app shows "Everything is free today"
    And the library app does not show "Hold it up"

  @react-native @ios
  Scenario: With a yes it is signed and held up on an iPhone, in an app made with React Native
    Given a PUT request to /_admin/apps/signed-react-iphone/composition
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
    And the library app is opened with the "appd-library://open?at=${sys:host.url}/signed-react-iphone/main/desk/mine" link
    And the "Empty it" button is tapped in the library app
    And the library app shows "Give the umbrella to whoever reads this"
    When the "I agree" button is tapped in the library app
    Then the library app shows "Hold it up"
    And the library app does not show "Give the umbrella to whoever reads this"

  @react-native @ios
  Scenario: What a component lays over the screen waits behind the question on an iPhone, in an app made with React Native
    Given a PUT request to /_admin/apps/signed-over-react-iphone/composition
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
    And the library app is opened with the "appd-library://open?at=${sys:host.url}/signed-over-react-iphone/main/desk/mine" link
    And the "Empty it" button is tapped in the library app
    And the library app shows "Give the umbrella to whoever reads this"
    And a 2nd ordered PUT request to /signed-over-react-iphone/main/poster
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | up | true |
    And the 2nd ordered request is executed
    When the "Not now" button is tapped in the library app
    Then the library app shows "Everything is free today"
    And the library app does not show "Hold it up"
