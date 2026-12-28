@android
Feature: The Android app goes on working with no connection
  The app carries appd's device host, as a library, and talks to that. While the origin can be
  reached it passes everything on. When it cannot, the components the composition allows on a
  device answer on the phone itself; what a person does is kept, and sent once when it is back.
  The phone's connection is really cut here: what it reaches the origin through goes away.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the wire fault proxy with the following properties:
      | url | http://127.0.0.1:8474 |

  Scenario: A shopper adds to their bag in the Android app with no connection
    Given a PUT request to /_admin/apps/droid-off/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | permissions | ACCESS_FINE_LOCATION                                                       |
      | host ports  | 8801, 4566                                                                 |
    And the shop app is opened with the "appd-screen://open?at=http://localhost:8801/droid-off/ecommerce/shop/product/mug&session=key-ada-5d0c81f3" link
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the "Bag (1)" button is shown in the shop app
    And the "Show what this is made of" button is scrolled into view in the shop app
    And within 30s the shop app shows "Works without a connection."
    And the droid-off connection is cut off
    And the "Add Matte Stoneware Mug to bag" button is scrolled into view in the shop app
    And a 2nd ordered GET request to /droid-off/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    When the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the 2nd ordered request is executed
    Then the "Bag (2)" button is shown in the shop app
    And the shop app shows "Offline. 1 change will be sent when you are back."
    And the response payload property lines[0].quantity is 1 for 2nd ordered response

  Scenario: What a shopper did with no connection is sent once when it is back, though the Android app was closed meanwhile
    Given a PUT request to /_admin/apps/droid-back-on/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | permissions | ACCESS_FINE_LOCATION                                                       |
      | host ports  | 8802, 4566                                                                 |
    And the shop app is opened with the "appd-screen://open?at=http://localhost:8802/droid-back-on/ecommerce/shop/product/mug&session=key-ada-5d0c81f3" link
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the "Bag (1)" button is shown in the shop app
    And the "Show what this is made of" button is scrolled into view in the shop app
    And within 30s the shop app shows "Works without a connection."
    And the droid-back-on connection is cut off
    And the "Add Matte Stoneware Mug to bag" button is scrolled into view in the shop app
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the "Bag (2)" button is shown in the shop app
    And the shop app is restarted
    And the shop app shows "Offline. 1 change will be sent when you are back."
    And the "Bag (2)" button is shown in the shop app
    And a 2nd ordered GET request to /droid-back-on/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    When the droid-back-on connection is restored
    And within 30s the shop app does not show "Offline. 1 change will be sent when you are back."
    And the 2nd ordered request is executed
    Then the "Bag (2)" button is shown in the shop app
    And the response payload property lines[0].quantity is 2 for 2nd ordered response

  Scenario: The Android app asks for the phone's owner before it shows what they want to bring back, with no connection
    Given the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 3m                |
    And the scene command is run with 'cut-off.mjs droid-show --whole'
    And the shop android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | permissions | ACCESS_FINE_LOCATION                                                       |
      | host ports  | 8803, 4566                                                                 |
    And the shop app is opened with the "appd-screen://open?at=http://localhost:8803/droid-show/ecommerce/shop/order/HW-21490&session=key-ada-5d0c81f3" link
    And the shop app shows "Order HW-21490"
    And the "Show what this is made of" button is scrolled into view in the shop app
    And within 30s the shop app shows "Works without a connection."
    And the droid-show connection is cut off
    And the "Return Matte Stoneware Mug" button is scrolled into view in the shop app
    When the "Return Matte Stoneware Mug" button is tapped in the shop app
    Then the shop app shows "Show who you are to return matte stoneware mug"
    And the "PIN area" field is shown in the shop app
    And the shop app does not show "Show this to a member of staff at Hartwell Mission Street."

  Scenario: Whoever cannot show that the Android phone is theirs shows no code with it
    Given the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 3m                |
    And the scene command is run with 'cut-off.mjs droid-stranger --whole --connected'
    And the shop android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | permissions | ACCESS_FINE_LOCATION                                                       |
      | host ports  | 8787, 4566                                                                 |
    And the shop app is opened with the "appd-screen://open?at=http://localhost:8787/droid-stranger/ecommerce/shop/order/HW-21490&session=key-ada-5d0c81f3" link
    And the shop app shows "Order HW-21490"
    And the "Return Matte Stoneware Mug" button is scrolled into view in the shop app
    And the "Return Matte Stoneware Mug" button is tapped in the shop app
    And the shop app shows "Show who you are to return matte stoneware mug"
    When the shop app's back button is pressed
    Then the shop app shows "Only this device's owner can do that"
    And the shop app does not show "Show this to a member of staff at Hartwell Mission Street."

  Scenario: Whoever goes on in the Android app does not wait for the screen they left
    Given a PUT request to /_admin/apps/droid-on/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                                                                                                                                                                            |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                                                                                                               |
      | scopes.main.components.placard.artifact       | roaming-placard@1.0.0                                                                                                                                                                                                     |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Desk"},{"at":"tickets","title":"Open tickets"},{"at":"ticket","title":"The latest"}]                                                                                                               |
      | scopes.main.components.placard.config.ways    | [{"id":"tickets","label":"Tickets","to":"tickets"},{"id":"latest","label":"The latest","to":"ticket"}]                                                                                                                    |
      | scopes.main.components.placard.config.panels  | [{"id":"home","screen":"home","slot":"main","says":"Good morning"},{"id":"tickets","screen":"tickets","slot":"main","says":"One is open"},{"id":"ticket","screen":"ticket","slot":"main","says":"The lift is out again"}] |
    And the request is executed
    And the shop android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | permissions | ACCESS_FINE_LOCATION                                                       |
      | host ports  | 8805, 4566                                                                 |
    And the shop app is opened with the "appd-screen://open?at=http://localhost:8805/droid-on/main/desk" link
    And the shop app shows "Good morning"
    And the droid-on connection is slowed by 7s
    When the "Tickets" button is tapped in the shop app
    And the "The latest" button is tapped in the shop app
    Then within 11s the shop app shows "The lift is out again"
