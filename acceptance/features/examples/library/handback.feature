Feature: A reader hands a book back at the desk
  A reader has Persuasion. Their page says so: a button there has their own phone ask whether they agree, and hold up what it signed. The
  desk's device reads that, takes the book back and shows a receipt, which the reader's phone reads with its camera. From then on the page says that
  the book is back, and nothing any more of until when it was lent.

  The desk's device has no connection. So the library knows nothing of the return yet, and what the reader's page says it has from the receipt.

  Here the app is nothing but the starter that comes with appd, with its camera. The helper's `serve` does what the desk's device and whoever holds it do: it reads
  the code from the phone's own screen. The phone's camera then sees the picture of the receipt. (The app begins anew for that, so the person
  presses the button once more, and the iPhone's line is cut once more.)

  Background:
    Given the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 3m                |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  @ios
  Scenario: With an iPhone that has no connection either
    Given the scene command is run with 'two-devices.mjs library-iphone --library'
    And the phone service with the following properties:
      | url | http://127.0.0.1:8797 |
    And the reader ios app with the following properties:
      | app         | test-ios/build/Starter.app |
      | device      | iPhone 17                  |
      | permissions | camera                     |
    And the reader app is opened with the "appd-starter://open?at=${sys:host.url}/library-iphone/main/desk/book/persuasion&edge=8797" link
    And the reader app shows "Due back on"
    And a POST request to /_edge/nodes/library-iphone-127-0-0-1-8787/sync on phone
    And the request is executed on phone
    And a 2nd ordered POST request to /_edge/nodes/library-iphone-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for 2nd ordered request on phone
    And the request payload properties for 2nd ordered request on phone are:
      | up | false |
    And the 2nd ordered request is executed on phone
    And the "Hand it back at the desk" button is tapped in the reader app
    And the reader app shows "Hand back Persuasion at the main library"
    And the "I agree" button is tapped in the reader app
    And the "Hold this up to the device at the desk. It is good for ten minutes." element is scrolled into view in the reader app
    And the helper command is run with 'serve http://127.0.0.1:8790/@library-iphone-desk/library-iphone/main --to card-desk --picture acceptance/compositions/library-iphone.png'
    And the reader app's camera sees compositions/library-iphone.png
    And the reader app is opened with the "appd-starter://open?at=${sys:host.url}/library-iphone/main/desk/book/persuasion&edge=8797" link
    And the reader app shows "Due back on"
    And a 3rd ordered POST request to /_edge/nodes/library-iphone-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for 3rd ordered request on phone
    And the request payload properties for 3rd ordered request on phone are:
      | up | false |
    And the 3rd ordered request is executed on phone
    And the "Hand it back at the desk" button is tapped in the reader app
    And the "I agree" button is tapped in the reader app
    When the "Then read their receipt" button is tapped in the reader app
    Then the reader app shows "Persuasion is back. Thank you."
    And the reader app does not show "Due back on"
    And the reader app does not show "Keep longer"
    And the reader app does not show "Hand it back at the desk"

  @android
  Scenario: With an Android phone
    Given the scene command is run with 'two-devices.mjs library-android --library'
    And the reader android app with the following properties:
      | apk         | test-android/build/outputs/apk/debug/starter-debug.apk |
      | device      | appd-phone                                             |
      | permissions | CAMERA                                                 |
      | host ports  | 8787                                                   |
    And the reader app is opened with the "appd-starter://open?at=http://localhost:8787/library-android/main/desk/book/persuasion" link
    And the reader app shows "Due back on"
    And the "Hand it back at the desk" button is tapped in the reader app
    And the reader app shows "Hand back Persuasion at the main library"
    And the "I agree" button is tapped in the reader app
    And the "Hold this up to the device at the desk. It is good for ten minutes." element is scrolled into view in the reader app
    And the helper command is run with 'serve http://127.0.0.1:8790/@library-android-desk/library-android/main --to card-desk --picture acceptance/compositions/library-android.png'
    And the reader app's camera sees compositions/library-android.png
    And the reader app is opened with the "appd-starter://open?at=http://localhost:8787/library-android/main/desk/book/persuasion" link
    And the "Hand it back at the desk" button is tapped in the reader app
    And the "I agree" button is tapped in the reader app
    When the "Then read their receipt" button is tapped in the reader app
    Then the reader app shows "Persuasion is back. Thank you."
    And the reader app does not show "Due back on"
    And the reader app does not show "Keep longer"
    And the reader app does not show "Hand it back at the desk"
