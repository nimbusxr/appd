Feature: What comes late does not move what somebody looks at
  A screen is made of parts by several teams, and one of them may come when somebody has been reading for a
  while: its component was installed just now, or the connection is back. Whoever is about to press a button
  finds it where it was. At the top of a page what is new is seen, for that is where it stands.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  @ios
  Scenario: What somebody reads on an iPhone stays where it is when more comes above it
    Given a PUT request to /_admin/apps/late-phone/composition
    And a request payload using an application/json payloads/long-answer.json resource
    And the request is executed
    And the desk ios app with the following properties:
      | app    | test-ios/build/Starter.app |
      | device | iPhone 17                  |
    And the desk app is opened with the "appd-starter://open?at=${sys:host.url}/late-phone/main/desk" link
    And the desk app shows "The first of thirty"
    And the "The twentieth of thirty" element is scrolled into view in the desk app
    And a 2nd ordered POST request to /_admin/apps/late-phone/scopes/main/components
    And a request payload using an application/json payloads/late-panels.json resource for 2nd ordered request
    When the 2nd ordered request is executed
    Then the desk app shows "Somebody came"
    And the desk app shows "The twentieth of thirty"

  @android
  Scenario: What somebody reads on an Android phone stays where it is when more comes above it
    Given a PUT request to /_admin/apps/late-droid/composition
    And a request payload using an application/json payloads/long-answer.json resource
    And the request is executed
    And the desk android app with the following properties:
      | apk        | test-android/build/outputs/apk/debug/starter-debug.apk |
      | device     | appd-phone                                             |
      | host ports | 8787                                                   |
    And the desk app is opened with the "appd-starter://open?at=http://localhost:8787/late-droid/main/desk" link
    And the desk app shows "The first of thirty"
    And the "The twentieth of thirty" element is scrolled into view in the desk app
    And a 2nd ordered POST request to /_admin/apps/late-droid/scopes/main/components
    And a request payload using an application/json payloads/late-panels.json resource for 2nd ordered request
    When the 2nd ordered request is executed
    Then the desk app shows "Somebody came"
    And the desk app shows "The twentieth of thirty"
