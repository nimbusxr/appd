Feature: What comes late does not move what somebody looks at
  A screen is made of parts by several teams, and one of them may come when somebody has been reading for a
  while: its component was installed just now, or the connection is back. Whoever is about to press a button
  finds it where it was: what is under a new part stays, and what is above it makes room. At the top of a page
  what is new is seen, for that is where it stands.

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
    And the "The last of thirty" element is scrolled into view
    And a 2nd ordered POST request to /_admin/apps/late-web/scopes/main/components
    And a request payload using an application/json payloads/late-panels.json resource for 2nd ordered request
    When the 2nd ordered request is executed
    Then the page shows "The last that came late, before the last of thirty"
    And the "The last of thirty" element has the data-seen attribute "yes"
    And the "The twenty-ninth of thirty" element has the data-seen attribute "no"

  Scenario: What somebody reads in a long list in a browser stays where it is when more rows come at its top
    Given a PUT request to /_admin/apps/late-rows-web/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                              |
      | scopes.main.components.desk.web               | guests-web@1.0.0                                                         |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                            |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Home"}]                                           |
      | scopes.main.components.placard.config.panels  | [{"id":"list","screen":"home","slot":"main","placard":"list","rows":60}] |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/late-rows-web/main |
    And the "/desk" page is opened
    And the "Row 20" element is scrolled into view
    And a 2nd ordered PUT request to /late-rows-web/main/placards/list
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | says | "80" |
    When the 2nd ordered request is executed
    Then the page shows "Row 80"
    And the "Row 20" element has the data-seen attribute "yes"
    And the "Row 60" element has the data-seen attribute "no"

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

  @ios
  Scenario: What somebody reads far down a page on an iPhone stays where it is, and all that is in view with it
    Given a PUT request to /_admin/apps/late-far-phone/composition
    And a request payload using an application/json payloads/long-page.json resource
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-ios/build/Starter.app |
      | device | iPhone 17                  |
    And the desk app is opened with the "appd-starter://open?at=${sys:host.url}/late-far-phone/main/desk" link
    And the desk app shows "The first of thirty"
    And the "The twenty-fifth of thirty" element is scrolled into view in the desk app
    And the desk app shows "The eighteenth of thirty"
    And a 2nd ordered POST request to /_admin/apps/late-far-phone/scopes/main/components
    And a request payload using an application/json payloads/late-panels.json resource for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | config.panels | [{"id":"rows","screen":"home","slot":"main","order":1,"rows":45},{"id":"now","screen":"home","slot":"main","order":249,"drawn":true,"says":"Just now"}] |
    When the 2nd ordered request is executed
    Then the desk app shows "Just now"
    And the desk app shows "The twenty-fifth of thirty"
    And the desk app shows "The eighteenth of thirty"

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

  @ios
  Scenario: What somebody reads in a long list on an iPhone stays where it is when more rows come at its top
    Given a PUT request to /_admin/apps/late-rows-phone/composition
    And a request payload using an application/json payloads/long-list.json resource
    And the request payload properties are:
      | scopes.main.components.placard.config.panels[0].rows | 30 |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-ios/build/Starter.app |
      | device | iPhone 17                  |
    And the desk app is opened with the "appd-starter://open?at=${sys:host.url}/late-rows-phone/main/desk" link
    And the desk app shows "Row 30"
    And the "The end of the list" element is scrolled into view in the desk app
    And a 2nd ordered PUT request to /late-rows-phone/main/placards/list
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | says | "38" |
    When the 2nd ordered request is executed
    Then the desk app shows '"38"'
    And the desk app shows "Row 1"
    And the desk app shows "The end of the list"

  @android
  Scenario: What somebody reads in a long list on an Android phone stays where it is when more rows come at its top
    Given a PUT request to /_admin/apps/late-rows-droid/composition
    And a request payload using an application/json payloads/long-list.json resource
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-android/build/outputs/apk/debug/starter-debug.apk |
      | device     | appd-phone                                             |
      | host ports | 8787                                                   |
    And the desk app is opened with the "appd-starter://open?at=http://localhost:8787/late-rows-droid/main/desk" link
    And the desk app shows "Row 60"
    And the "The end of the list" element is scrolled into view in the desk app
    And a 2nd ordered PUT request to /late-rows-droid/main/placards/list
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | says | "80" |
    When the 2nd ordered request is executed
    Then the desk app shows '"80"'
    And the desk app shows "Row 1"
    And the desk app shows "The end of the list"

  @flutter @ios
  Scenario: What somebody reads in a long list in an app made with Flutter on an iPhone stays where it is when more rows come at its top
    Given a PUT request to /_admin/apps/late-rows-flutter-phone/composition
    And a request payload using an application/json payloads/long-list.json resource
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-flutter/build/ios/iphonesimulator/Runner.app |
      | device | iPhone 17                                         |
    And the desk app is opened with the "appd-flutter://open?at=${sys:host.url}/late-rows-flutter-phone/main/desk" link
    And the desk app shows "Row 60"
    And the "The end of the list" element is scrolled into view in the desk app
    And a 2nd ordered PUT request to /late-rows-flutter-phone/main/placards/list
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | says | "80" |
    When the 2nd ordered request is executed
    Then the desk app shows '"80"'
    And the desk app shows "Row 1"
    And the desk app shows "The end of the list"

  @flutter @android
  Scenario: What somebody reads in a long list in an app made with Flutter on an Android phone stays where it is when more rows come at its top
    Given a PUT request to /_admin/apps/late-rows-flutter-droid/composition
    And a request payload using an application/json payloads/long-list.json resource
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-flutter/build/app/outputs/flutter-apk/app-debug.apk |
      | device     | appd-phone                                               |
      | host ports | 8787                                                     |
    And the desk app is opened with the "appd-flutter://open?at=http://localhost:8787/late-rows-flutter-droid/main/desk" link
    And the desk app shows "Row 60"
    And the "The end of the list" element is scrolled into view in the desk app
    And a 2nd ordered PUT request to /late-rows-flutter-droid/main/placards/list
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | says | "80" |
    When the 2nd ordered request is executed
    Then the desk app shows '"80"'
    And the desk app shows "Row 1"
    And the desk app shows "The end of the list"

  @react-native @ios
  Scenario: What somebody reads in a long list in an app made with React Native on an iPhone stays where it is when more rows come at its top
    Given a PUT request to /_admin/apps/late-rows-react-phone/composition
    And a request payload using an application/json payloads/long-list.json resource
    And the request is executed
    And the desk ios app with the following properties:
      | app    | ../examples/library/react-native/ios/build/app/Build/Products/Release-iphonesimulator/Library.app |
      | device | iPhone 17                                                                                         |
    And the desk app is opened with the "appd-library://open?at=${sys:host.url}/late-rows-react-phone/main/desk" link
    And the desk app shows "Row 60"
    And the "The end of the list" element is scrolled into view in the desk app
    And a 2nd ordered PUT request to /late-rows-react-phone/main/placards/list
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | says | "80" |
    When the 2nd ordered request is executed
    Then the desk app shows '"80"'
    And the desk app shows "Row 1"
    And the desk app shows "The end of the list"

  @react-native @android
  Scenario: What somebody reads in a long list in an app made with React Native on an Android phone stays where it is when more rows come at its top
    Given a PUT request to /_admin/apps/late-rows-react-droid/composition
    And a request payload using an application/json payloads/long-list.json resource
    And the request is executed
    And the desk android app with the following properties:
      | apk        | ../examples/library/react-native/android/app/build/outputs/apk/debug/app-debug.apk |
      | device     | appd-phone                                                                         |
      | host ports | 8787                                                                               |
    And the desk app is opened with the "appd-library://open?at=http://localhost:8787/late-rows-react-droid/main/desk" link
    And the desk app shows "Row 60"
    And the "The end of the list" element is scrolled into view in the desk app
    And a 2nd ordered PUT request to /late-rows-react-droid/main/placards/list
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | says | "80" |
    When the 2nd ordered request is executed
    Then the desk app shows '"80"'
    And the desk app shows "Row 1"
    And the desk app shows "The end of the list"
