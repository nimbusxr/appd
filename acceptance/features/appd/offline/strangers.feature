Feature: Nobody else uses the node that a device carries
  What a device keeps of somebody is theirs, and belongs to the app they use. An app that carries a
  node asks it at an address that every other app on the phone reaches as well, so the node answers
  that app and no other. A node that runs as a program is looked after by whoever is at its machine,
  and by no web page of another address that they open there; nor does such a page change anything in
  the application, as if it were done on that device. And a link may come from anybody: it takes
  an app to a screen of what it shows already, and nowhere else.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the others command with the following properties:
      | command | mise exec -- node strangers.mjs |
      | dir     | scenes                          |
      | timeout | 1m                              |

  @asvs:3.5.1
  Scenario: A web page of another address that somebody opens on the machine does nothing with its node, or through it
    Given the scene command with the following properties:
      | command | mise exec -- node limits.mjs |
      | dir     | scenes                       |
      | timeout | 3m                           |
    And the scene command is run with 'open strangers-page'
    When the others command is run with 'page strangers-page'
    Then the others command's output has the following properties:
      | got     | nothing |
      | status  | "403"   |
      | led     | nothing |
      | link    | up      |
      | started | false   |

  @ios
  Scenario: Another app on the iPhone is not answered by the node that this app carries
    Given a PUT request to /_admin/apps/ios-others/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location                                       |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ios-others/ecommerce/shop/product/mug&session=key-ada-5d0c81f3" link
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the "Bag (1)" button is shown in the shop app
    When the others command is run with 'app ios ios-others-127-0-0-1-8787'
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    Then the others command's output has the following properties:
      | got    | nothing |
      | status | "403"   |
    And the "Bag (2)" button is shown in the shop app

  @ios
  Scenario: A link from elsewhere takes the iOS app to no other server, and signs nobody else in
    Given a PUT request to /_admin/apps/ios-lured/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /ios-lured/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location                                       |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ios-lured/ecommerce/shop&session=key-ada-5d0c81f3" link
    And the "Bag (1)" button is shown in the shop app
    When the shop app is opened with the "appd-screen://open?as=released&at=https://elsewhere.example/ios-lured/ecommerce/shop&session=key-bob-92ae4b17" link
    Then the shop app shows "That is not a screen's address"
    And the "Bag (1)" button is shown in the shop app

  @ios
  Scenario: A link to a screen of what the iOS app shows is followed, as whoever is signed in there
    Given a PUT request to /_admin/apps/ios-followed/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /ios-followed/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location                                       |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ios-followed/ecommerce/shop&session=key-ada-5d0c81f3" link
    And the "Bag (1)" button is shown in the shop app
    When the shop app is opened with the "appd-screen://open?as=released&at=${sys:host.url}/ios-followed/ecommerce/shop/product/mug&session=key-bob-92ae4b17" link
    Then the "Add Matte Stoneware Mug to bag" button is shown in the shop app
    And the "Bag (1)" button is shown in the shop app

  @android
  Scenario: Another app on the Android phone is not answered by the node that this app carries
    Given a PUT request to /_admin/apps/droid-others/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | permissions | ACCESS_FINE_LOCATION                                                       |
      | host ports  | 8787, 4566                                                                 |
    And the shop app is opened with the "appd-screen://open?at=http://localhost:8787/droid-others/ecommerce/shop/product/mug&session=key-ada-5d0c81f3" link
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the "Bag (1)" button is shown in the shop app
    When the others command is run with 'app android droid-others-localhost-8787'
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    Then the others command's output has the following properties:
      | got    | nothing |
      | status | "403"   |
    And the "Bag (2)" button is shown in the shop app

  @android
  Scenario: A link from elsewhere takes the Android app to no other server, and signs nobody else in
    Given a PUT request to /_admin/apps/droid-lured/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /droid-lured/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And the shop android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | permissions | ACCESS_FINE_LOCATION                                                       |
      | host ports  | 8787, 4566                                                                 |
    And the shop app is opened with the "appd-screen://open?at=http://localhost:8787/droid-lured/ecommerce/shop&session=key-ada-5d0c81f3" link
    And the "Bag (1)" button is shown in the shop app
    When the shop app is opened with the "appd-screen://open?as=released&at=https://elsewhere.example/droid-lured/ecommerce/shop&session=key-bob-92ae4b17" link
    Then the shop app shows "That is not a screen's address"
    And the "Bag (1)" button is shown in the shop app

  @android
  Scenario: A link to a screen of what the Android app shows is followed, as whoever is signed in there
    Given a PUT request to /_admin/apps/droid-followed/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /droid-followed/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And the shop android app with the following properties:
      | apk         | ../examples/omnichannel/android/build/outputs/apk/debug/hartwell-debug.apk |
      | device      | appd-phone                                                                 |
      | permissions | ACCESS_FINE_LOCATION                                                       |
      | host ports  | 8787, 4566                                                                 |
    And the shop app is opened with the "appd-screen://open?at=http://localhost:8787/droid-followed/ecommerce/shop&session=key-ada-5d0c81f3" link
    And the "Bag (1)" button is shown in the shop app
    When the shop app is opened with the "appd-screen://open?as=released&at=http://localhost:8787/droid-followed/ecommerce/shop/product/mug&session=key-bob-92ae4b17" link
    Then the "Add Matte Stoneware Mug to bag" button is shown in the shop app
    And the "Bag (1)" button is shown in the shop app
