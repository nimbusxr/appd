Feature: A press takes somebody outside from an app on a phone, and back into it
  What visits.feature shows in a browser holds in an app on a phone too, whatever it is made with: the page opens in the system's own window over the app.
  Each of these apps is nothing but the starter that comes with appd. None of them says where people come back to, and nothing was set up for it.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  @ios
  Scenario: They pay in a window over the app and are back in it on an iPhone
    Given a PUT request to /_admin/apps/visit-iphone/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0              |
      | scopes.main.components.toll.artifact           | toll@1.0.0               |
      | scopes.main.components.toll.config.office      | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0            |
      | scopes.main.components.greeter.config.visitors | true                     |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-ios/build/Starter.app |
      | device | iPhone 17                  |
    And the desk app is opened with the "appd-starter://open?at=${sys:host.url}/visit-iphone/main/desk/bridge" link
    And the "Pay the toll" button is tapped in the desk app
    And the desk app's dialog is accepted
    And the desk app shows "Toll 1 is one crown."
    When the "Pay one crown" text is tapped in the desk app
    Then the desk app shows "The toll is paid"

  @android
  Scenario: They pay in a window over the app and are back in it on an Android phone
    Given a PUT request to /_admin/apps/visit-android/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0              |
      | scopes.main.components.toll.artifact           | toll@1.0.0               |
      | scopes.main.components.toll.config.office      | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0            |
      | scopes.main.components.greeter.config.visitors | true                     |
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-android/build/outputs/apk/debug/starter-debug.apk |
      | device     | appd-phone                                             |
      | host ports | 8787, 8086                                             |
    And the desk app is opened with the "appd-starter://open?at=http://localhost:8787/visit-android/main/desk/bridge" link
    And the "Pay the toll" button is tapped in the desk app
    And within 30s the desk app shows "Toll 1 is one crown."
    When the "Pay one crown" text is tapped in the desk app
    Then the desk app shows "The toll is paid"

  @android
  Scenario: Somebody takes their time outside, and Android takes the app its connection meanwhile: they are back, and it is paid
    Given a PUT request to /_admin/apps/visit-longer/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0              |
      | scopes.main.components.toll.artifact           | toll@1.0.0               |
      | scopes.main.components.toll.config.office      | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0            |
      | scopes.main.components.greeter.config.visitors | true                     |
    And the request is executed
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |
    And the desk android app with the following properties:
      | apk        | test-android/build/outputs/apk/debug/starter-debug.apk |
      | device     | appd-phone                                             |
      | host ports | 8787, 8086                                             |
    And the desk app is opened with the "appd-starter://open?at=http://localhost:8787/visit-longer/main/desk/bridge" link
    And the "Pay the toll" button is tapped in the desk app
    And within 30s the desk app shows "Toll 1 is one crown."
    And the helper command is run with "until /visit-longer/_health ok=true --steady 9"
    When the "Pay one crown" text is tapped in the desk app
    Then the desk app shows "The toll is paid"

  @android @flutter
  Scenario: They pay in a window over the app and are back in it on an Android phone, in an app made with Flutter
    Given a PUT request to /_admin/apps/visit-flutter-android/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0              |
      | scopes.main.components.toll.artifact           | toll@1.0.0               |
      | scopes.main.components.toll.config.office      | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0            |
      | scopes.main.components.greeter.config.visitors | true                     |
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-flutter/build/app/outputs/flutter-apk/app-debug.apk |
      | device     | appd-phone                                               |
      | host ports | 8787, 8086                                               |
    And the desk app is opened with the "appd-flutter://open?at=http://localhost:8787/visit-flutter-android/main/desk/bridge" link
    And the "Pay the toll" button is tapped in the desk app
    And within 30s the desk app shows "Toll 1 is one crown."
    When the "Pay one crown" text is tapped in the desk app
    Then the desk app shows "The toll is paid"

  @ios @flutter
  Scenario: They pay in a window over the app and are back in it on an iPhone, in an app made with Flutter
    Given a PUT request to /_admin/apps/visit-flutter-iphone/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0              |
      | scopes.main.components.toll.artifact           | toll@1.0.0               |
      | scopes.main.components.toll.config.office      | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0            |
      | scopes.main.components.greeter.config.visitors | true                     |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-flutter/build/ios/iphonesimulator/Runner.app |
      | device | iPhone 17                                         |
    And the desk app is opened with the "appd-flutter://open?at=${sys:host.url}/visit-flutter-iphone/main/desk/bridge" link
    And the "Pay the toll" button is tapped in the desk app
    And the desk app's dialog is accepted
    And the desk app shows "Toll 1 is one crown."
    When the "Pay one crown" text is tapped in the desk app
    Then the desk app shows "The toll is paid"

  @android @react-native
  Scenario: They pay in a window over the app and are back in it on an Android phone, in an app made with React Native
    Given a PUT request to /_admin/apps/visit-react-android/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0              |
      | scopes.main.components.toll.artifact           | toll@1.0.0               |
      | scopes.main.components.toll.config.office      | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0            |
      | scopes.main.components.greeter.config.visitors | true                     |
    And the request is executed
    And the desk android app with the following properties:
      | apk        | ../examples/library/react-native/android/app/build/outputs/apk/debug/app-debug.apk |
      | device     | appd-phone                                                                         |
      | host ports | 8787, 8086                                                                         |
    And the desk app is opened with the "appd-library://open?at=http://localhost:8787/visit-react-android/main/desk/bridge" link
    And the "Pay the toll" button is tapped in the desk app
    And within 30s the desk app shows "Toll 1 is one crown."
    When the "Pay one crown" text is tapped in the desk app
    Then the desk app shows "The toll is paid"

  @ios @react-native
  Scenario: They pay in a window over the app and are back in it on an iPhone, in an app made with React Native
    Given a PUT request to /_admin/apps/visit-react-iphone/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0              |
      | scopes.main.components.toll.artifact           | toll@1.0.0               |
      | scopes.main.components.toll.config.office      | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0            |
      | scopes.main.components.greeter.config.visitors | true                     |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | ../examples/library/react-native/ios/build/app/Build/Products/Release-iphonesimulator/Library.app |
      | device | iPhone 17                                                                                         |
    And the desk app is opened with the "appd-library://open?at=${sys:host.url}/visit-react-iphone/main/desk/bridge" link
    And the "Pay the toll" button is tapped in the desk app
    And the desk app's dialog is accepted
    And the desk app shows "Toll 1 is one crown."
    When the "Pay one crown" text is tapped in the desk app
    Then the desk app shows "The toll is paid"
