Feature: What comes late does not move what somebody looks at
  A screen is made of parts by several teams, and one of them may come when somebody has been reading for a
  while: its component was installed just now, or the connection is back. Whoever is about to press a button
  finds it where it was: what is under a new part stays, and what is above it makes room. (A browser does this by
  itself, and keeps the uppermost of what is in view.) At the top of a page what is new is seen, for that is where
  it stands.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: What somebody reads in a browser stays where it is when more comes above it
    Given a PUT request to /_admin/apps/late-web/composition
    And a request payload using an application/json payloads/long-page.json resource
    And the request payload properties are:
      | scopes.main.components.desk.web | guests-web@1.0.0 |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/late-web/main |
    And the "/desk" page is opened
    And the "The twenty-ninth of thirty" element is scrolled into view
    And a 2nd ordered POST request to /_admin/apps/late-web/scopes/main/components
    And a request payload using an application/json payloads/late-panels.json resource for 2nd ordered request
    When the 2nd ordered request is executed
    Then the page shows "The last that came late, before the last of thirty"
    And the "The twenty-ninth of thirty" element has the data-seen attribute "yes"
    And the "The first of thirty" element has the data-seen attribute "no"

  @ios
  Scenario: What somebody reads on an iPhone stays where it is when more comes above it
    Given a PUT request to /_admin/apps/late-phone/composition
    And a request payload using an application/json payloads/long-page.json resource
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-ios/build/Starter.app |
      | device | iPhone 17                  |
    And the desk app is opened with the "appd-starter://open?at=${sys:host.url}/late-phone/main/desk" link
    And the desk app shows "The first of thirty"
    And the "The last of thirty" element is scrolled into view in the desk app
    And a 2nd ordered POST request to /_admin/apps/late-phone/scopes/main/components
    And a request payload using an application/json payloads/late-panels.json resource for 2nd ordered request
    When the 2nd ordered request is executed
    Then the desk app shows "The last that came late, before the last of thirty"
    And the desk app shows "The last of thirty"

  @android
  Scenario: What somebody reads on an Android phone stays where it is when more comes above it
    Given a PUT request to /_admin/apps/late-droid/composition
    And a request payload using an application/json payloads/long-page.json resource
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-android/build/outputs/apk/debug/starter-debug.apk |
      | device     | appd-phone                                             |
      | host ports | 8787                                                   |
    And the desk app is opened with the "appd-starter://open?at=http://localhost:8787/late-droid/main/desk" link
    And the desk app shows "The first of thirty"
    And the "The last of thirty" element is scrolled into view in the desk app
    And a 2nd ordered POST request to /_admin/apps/late-droid/scopes/main/components
    And a request payload using an application/json payloads/late-panels.json resource for 2nd ordered request
    When the 2nd ordered request is executed
    Then the desk app shows "The last that came late, before the last of thirty"
    And the desk app shows "The last of thirty"

  @flutter @ios
  Scenario: What somebody reads in an app made with Flutter on an iPhone stays where it is when more comes above it
    Given a PUT request to /_admin/apps/late-flutter-phone/composition
    And a request payload using an application/json payloads/long-page.json resource
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-flutter/build/ios/iphonesimulator/Runner.app |
      | device | iPhone 17                                         |
    And the desk app is opened with the "appd-flutter://open?at=${sys:host.url}/late-flutter-phone/main/desk" link
    And the desk app shows "The first of thirty"
    And the "The last of thirty" element is scrolled into view in the desk app
    And a 2nd ordered POST request to /_admin/apps/late-flutter-phone/scopes/main/components
    And a request payload using an application/json payloads/late-panels.json resource for 2nd ordered request
    When the 2nd ordered request is executed
    Then the desk app shows "The last that came late, before the last of thirty"
    And the desk app shows "The last of thirty"

  @flutter @android
  Scenario: What somebody reads in an app made with Flutter on an Android phone stays where it is when more comes above it
    Given a PUT request to /_admin/apps/late-flutter-droid/composition
    And a request payload using an application/json payloads/long-page.json resource
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-flutter/build/app/outputs/flutter-apk/app-debug.apk |
      | device     | appd-phone                                               |
      | host ports | 8787                                                     |
    And the desk app is opened with the "appd-flutter://open?at=http://localhost:8787/late-flutter-droid/main/desk" link
    And the desk app shows "The first of thirty"
    And the "The last of thirty" element is scrolled into view in the desk app
    And a 2nd ordered POST request to /_admin/apps/late-flutter-droid/scopes/main/components
    And a request payload using an application/json payloads/late-panels.json resource for 2nd ordered request
    When the 2nd ordered request is executed
    Then the desk app shows "The last that came late, before the last of thirty"
    And the desk app shows "The last of thirty"

  @react-native @ios
  Scenario: What somebody reads in an app made with React Native on an iPhone stays where it is when more comes above it
    Given a PUT request to /_admin/apps/late-react-phone/composition
    And a request payload using an application/json payloads/long-page.json resource
    And the request is executed
    And the desk ios app with the following properties:
      | app    | ../examples/library/react-native/ios/build/app/Build/Products/Release-iphonesimulator/Library.app |
      | device | iPhone 17                                                                                         |
    And the desk app is opened with the "appd-library://open?at=${sys:host.url}/late-react-phone/main/desk" link
    And the desk app shows "The first of thirty"
    And the "The last of thirty" element is scrolled into view in the desk app
    And a 2nd ordered POST request to /_admin/apps/late-react-phone/scopes/main/components
    And a request payload using an application/json payloads/late-panels.json resource for 2nd ordered request
    When the 2nd ordered request is executed
    Then the desk app shows "The last that came late, before the last of thirty"
    And the desk app shows "The last of thirty"

  @react-native @android
  Scenario: What somebody reads in an app made with React Native on an Android phone stays where it is when more comes above it
    Given a PUT request to /_admin/apps/late-react-droid/composition
    And a request payload using an application/json payloads/long-page.json resource
    And the request is executed
    And the desk android app with the following properties:
      | apk        | ../examples/library/react-native/android/app/build/outputs/apk/debug/app-debug.apk |
      | device     | appd-phone                                                                         |
      | host ports | 8787                                                                               |
    And the desk app is opened with the "appd-library://open?at=http://localhost:8787/late-react-droid/main/desk" link
    And the desk app shows "The first of thirty"
    And the "The last of thirty" element is scrolled into view in the desk app
    And a 2nd ordered POST request to /_admin/apps/late-react-droid/scopes/main/components
    And a request payload using an application/json payloads/late-panels.json resource for 2nd ordered request
    When the 2nd ordered request is executed
    Then the desk app shows "The last that came late, before the last of thirty"
    And the desk app shows "The last of thirty"
