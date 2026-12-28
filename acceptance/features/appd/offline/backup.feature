Feature: Nobody is signed in on another phone because of a backup
  A phone's backup has what its apps wrote down, and whoever restores it has that on another phone. Who is signed in is in the
  phone's own safe, which no backup takes along, and so is what a device copied from the origin: it is copied again. Whoever
  opens the app again on the same phone is still signed in.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  @ios
  Scenario: Who is signed in is in no backup of an iPhone, and still signed in when the app is opened again
    Given a PUT request to /_admin/apps/backup-iphone/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0             |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0           |
      | scopes.main.components.guestbook.artifact      | roaming-guestbook@1.0.0 |
      | scopes.main.components.guestbook.config.people | true                    |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | ../examples/omnichannel/ios/build/Hartwell.app |
      | device | iPhone 17                                      |
    And the desk app is opened with the "appd-screen://open?at=${sys:host.url}/backup-iphone/main/desk&session=ada-of-the-iphone" link
    And the "What did I do here?" button is scrolled into view in the desk app
    And the desk app shows "ada-of-the-iphone is here"
    When the desk app is restarted
    And the "What did I do here?" button is scrolled into view in the desk app
    And the desk app shows "ada-of-the-iphone is here"
    And the helper command is run with "backup dev.appd.hartwell ada-of-the-iphone backup-iphone/main/desk"
    Then the helper command's output has the following properties:
      | words[0].in    | []                                          |
      | words[1].in[0] | Library/Preferences/dev.appd.hartwell.plist |
    And the helper command's output contains "Library/Application Support/edge"

  @android
  Scenario: Who is signed in is in no backup of an Android phone, and still signed in when the app is opened again
    Given a PUT request to /_admin/apps/backup-android/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0             |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0           |
      | scopes.main.components.guestbook.artifact      | roaming-guestbook@1.0.0 |
      | scopes.main.components.guestbook.config.people | true                    |
    And the request is executed
    And the desk android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | permissions | ACCESS_FINE_LOCATION                                                       |
      | host ports  | 8787, 4566                                                                 |
    And the desk app is opened with the "appd-screen://open?at=http://localhost:8787/backup-android/main/desk&session=ada-of-the-android" link
    And the "What did I do here?" button is scrolled into view in the desk app
    And the desk app shows "ada-of-the-android is here"
    When the desk app is restarted
    And the "What did I do here?" button is scrolled into view in the desk app
    And the desk app shows "ada-of-the-android is here"
    And the helper command is run with "backup dev.appd.hartwell ada-of-the-android backup-android/main/desk"
    Then the helper command's output has the following properties:
      | words[0].in    | []                    |
      | words[1].in[0] | shared_prefs/appd.xml |
