@android
Feature: The same screens in an Android app
  What is on a screen, and where it is, the application's components say. The Android app is a UI
  library in Jetpack Compose on an SDK that draws nothing: neither knows a component or an
  address. So it shows what the web and the iOS app show, and what a team installs is in it a
  moment later, with no release of the app.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A shopper buys something to collect, in the Android app
    Given a PUT request to /_admin/apps/droid-buy/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /droid-buy/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered GET request to /droid-buy/store-001/inventory/mug
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And the shop android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | permissions | ACCESS_FINE_LOCATION                                                       |
      | host ports  | 8787, 4566                                                                 |
    And the shop app is opened with the "appd-screen://open?at=http://localhost:8787/droid-buy/ecommerce/shop/product/mug&session=key-ada-5d0c81f3" link
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the "Bag (1)" button is shown in the shop app
    And the "Bag (1)" button is tapped in the shop app
    And the "Check out" button is scrolled into view in the shop app
    And the "Check out" button is tapped in the shop app
    And the shop app shows "How would you like to get it?"
    And the "Pick up at Hartwell Mission Street" element is scrolled into view in the shop app
    And the "Pick up at Hartwell Mission Street" element is tapped in the shop app
    And the "Place order" button is scrolled into view in the shop app
    When the "Place order" button is tapped in the shop app
    And the shop app shows "We are putting your order together at Hartwell Mission Street"
    And the 3rd ordered request is executed
    And the "Charged to your card" element is scrolled into view in the shop app
    Then the shop app shows "Charged to your card"
    And the shop app shows "$13.05"
    And the response payload properties for 3rd ordered response are:
      | onHand   | 5 |
      | reserved | 1 |

  Scenario: A visitor signs in at the provider from the Android app, and their bag comes with them
    Given a PUT request to /_admin/apps/droid-signs-in/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /droid-signs-in/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | onHand | 10 |
    And the 2nd ordered request is executed
    And the shop android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | host ports  | 8787, 4566, 5556                                                           |
      | permissions | ACCESS_FINE_LOCATION                                                       |
    And the shop app is opened with the "appd-screen://open?at=http://localhost:8787/droid-signs-in/ecommerce/shop/product/mug" link
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the "Bag (1)" button is shown in the shop app
    And the "Bag (1)" button is tapped in the shop app
    And the "Check out" button is scrolled into view in the shop app
    And the "Check out" button is tapped in the shop app
    And the "Sign in to check out" button is tapped in the shop app
    And the "Sign in or create an account" button is tapped in the shop app
    And the "Email Address email address" field is tapped in the shop app
    And the "Email Address email address" field in the shop app is filled with "ada@example.com"
    And the "Password password" field in the shop app is filled with "lovelace-1843"
    When the "Login" button is tapped in the shop app
    Then the shop app shows "How would you like to get it?"
    And the shop app shows "Matte Stoneware Mug"

  Scenario: A team's panel appears in the open Android app when its component is installed
    Given a PUT request to /_admin/apps/droid-panel/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered DELETE request to /_admin/apps/droid-panel/scopes/ecommerce/components/inventory-ui
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /droid-panel/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | onHand | 10 |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /_admin/apps/droid-panel/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | artifact | inventory-ui@1.0.0 |
    And the shop android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | permissions | ACCESS_FINE_LOCATION                                                       |
      | host ports  | 8787, 4566                                                                 |
      | location    | 37.80000, -122.41000                                                       |
    And the shop app is opened with the "appd-screen://open?at=http://localhost:8787/droid-panel/ecommerce/shop/product/mug" link
    And the shop app shows "Matte Stoneware Mug"
    And the shop app does not show "In stock and ready to ship"
    And the "Show what this is made of" button is scrolled into view in the shop app
    When the 4th ordered request is executed
    Then the shop app shows "In stock and ready to ship"

  Scenario: The Android app becomes the store's while the phone is inside it
    Given a PUT request to /_admin/apps/droid-inside/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /droid-inside/store-001/inventory/backpack/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 6 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And the shop android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | permissions | ACCESS_FINE_LOCATION                                                       |
      | host ports  | 8787, 4566                                                                 |
      | location    | 37.76515, -122.41962                                                       |
    And the shop app is opened with the "appd-screen://open?at=http://localhost:8787/droid-inside/ecommerce/shop/product/backpack" link
    And the shop app shows "In store · Hartwell Mission Street"
    And the "Show me the way" button is scrolled into view in the shop app
    And the shop app shows "Aisle B3 · 6 on the shelf"
    When the "Show me the way" button is tapped in the shop app
    Then the shop app shows "Aisle B3 · about 5 m"
    And the "Map of Hartwell Mission Street" element is shown in the shop app

  Scenario: Staff sign in with a badge in the Android app, and nothing is shown before
    Given a PUT request to /_admin/apps/droid-badge/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the handheld android app with the following properties:
      | apk        | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device     | appd-phone                                                                 |
      | host ports | 8787, 4566                                                                 |
    And the handheld app is opened with the "appd-screen://open?at=http://localhost:8787/droid-badge/store-001/handheld" link
    And the handheld app shows "Start your shift"
    And the handheld app does not show "Pickup orders"
    And the "Badge number" field in the handheld app is filled with '"1001"'
    And the "PIN" field in the handheld app is filled with '"2468"'
    When the "Sign in" button is tapped in the handheld app
    Then the handheld app shows "Pickup orders"
    And the handheld app shows "No orders waiting"

  Scenario: The back button of an Android phone goes to the screen before
    Given a PUT request to /_admin/apps/droid-back/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | permissions | ACCESS_FINE_LOCATION                                                       |
      | host ports  | 8787, 4566                                                                 |
    And the shop app is opened with the "appd-screen://open?at=http://localhost:8787/droid-back/ecommerce/shop&session=key-ada-5d0c81f3" link
    And the "Matte Stoneware Mug Matte glaze, 12 oz $12.00" button is scrolled into view in the shop app
    And the "Matte Stoneware Mug Matte glaze, 12 oz $12.00" button is tapped in the shop app
    And the "Add Matte Stoneware Mug to bag" button is shown in the shop app
    When the shop app's back button is pressed
    Then the shop app does not show "Add to bag"
    And the "Matte Stoneware Mug Matte glaze, 12 oz $12.00" button is scrolled into view in the shop app

  Scenario: A shopper scans a shelf tag with the camera of an Android phone
    Given a PUT request to /_admin/apps/droid-scan/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | permissions | ACCESS_FINE_LOCATION, CAMERA                                               |
      | host ports  | 8787, 4566                                                                 |
      | location    | 37.76515, -122.41962                                                       |
    And the shop app's camera sees demos/codes/boots.png
    And the shop app is opened with the "appd-screen://open?at=http://localhost:8787/droid-scan/ecommerce/shop/product/backpack" link
    And the shop app shows "In store · Hartwell Mission Street"
    And the "Show me the way" button is scrolled into view in the shop app
    And the "Show me the way" button is tapped in the shop app
    And the "Scan a shelf tag" button is scrolled into view in the shop app
    When the "Scan a shelf tag" button is tapped in the shop app
    Then within 20s the shop app shows "Fell Walking Boots"
    And the shop app shows "$149.00"
