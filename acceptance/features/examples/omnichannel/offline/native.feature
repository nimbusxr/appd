@ios
Feature: The iOS app goes on working with no connection
  The app carries a node of the application inside it: the edge host, as a library. It asks
  that node what a screen is made of, exactly as it would ask the origin. While the origin can
  be reached the node passes everything on. When it cannot, the components embedded in it
  answer on the phone itself, and what the shopper does is kept and sent when the phone is back.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A shopper adds to their bag in the iOS app with no connection
    Given a PUT request to /_admin/apps/ios-off/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the phone service with the following properties:
      | url | http://127.0.0.1:8791 |
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location                                       |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ios-off/ecommerce/shop/product/mug&session=key-ada-5d0c81f3&edge=8791" link
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the "Bag (1)" button is shown in the shop app
    And a POST request to /_edge/nodes/ios-off-127-0-0-1-8787/sync on phone
    And the request is executed on phone
    And a 2nd ordered POST request to /_edge/nodes/ios-off-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for 2nd ordered request on phone
    And the request payload properties for 2nd ordered request on phone are:
      | up | false |
    And the 2nd ordered request is executed on phone
    And a 2nd ordered GET request to /ios-off/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    When the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the 2nd ordered request is executed
    Then the "Bag (2)" button is shown in the shop app
    And the shop app shows "Offline. 1 change will be sent when you are back."
    And the response payload property lines[0].quantity is 1 for 2nd ordered response

  Scenario: What a shopper did in the iOS app with no connection is sent when it is back
    Given a PUT request to /_admin/apps/ios-back/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the phone service with the following properties:
      | url | http://127.0.0.1:8792 |
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location                                       |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ios-back/ecommerce/shop/product/mug&session=key-ada-5d0c81f3&edge=8792" link
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the "Bag (1)" button is shown in the shop app
    And a POST request to /_edge/nodes/ios-back-127-0-0-1-8787/sync on phone
    And the request is executed on phone
    And a 2nd ordered POST request to /_edge/nodes/ios-back-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for 2nd ordered request on phone
    And the request payload properties for 2nd ordered request on phone are:
      | up | false |
    And the 2nd ordered request is executed on phone
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the "Bag (2)" button is shown in the shop app
    And a 3rd ordered POST request to /_edge/nodes/ios-back-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for 3rd ordered request on phone
    And the request payload properties for 3rd ordered request on phone are:
      | up | true |
    And a 2nd ordered GET request to /ios-back/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    When the 3rd ordered request is executed on phone
    And the 2nd ordered request is executed
    Then the response payload properties for 3rd ordered response on phone are:
      | link           | up |
      | outbox.applied | 1  |
      | outbox.pending | 0  |
    And the response payload property lines[0].quantity is 2 for 2nd ordered response
    And the "Bag (2)" button is shown in the shop app

  Scenario: A shopper who pays in the iOS app with no connection is shown the order when it is back
    Given a PUT request to /_admin/apps/ios-paid/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /ios-paid/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And the phone service with the following properties:
      | url | http://127.0.0.1:8796 |
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location                                       |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ios-paid/ecommerce/shop/product/mug&session=key-ada-5d0c81f3&edge=8796" link
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the "Bag (1)" button is shown in the shop app
    And the "Bag (1)" button is tapped in the shop app
    And the "Check out" button is tapped in the shop app
    And the "Pick up at Hartwell Mission Street, Free" button is tapped in the shop app
    And a POST request to /_edge/nodes/ios-paid-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for request on phone
    And the request payload properties for request on phone are:
      | up | false |
    And the request is executed on phone
    And the "Place order" button is tapped in the shop app
    And the shop app shows "Offline. 1 change will be sent when you are back."
    And the "Place order" button is shown in the shop app
    And a 2nd ordered POST request to /_edge/nodes/ios-paid-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for 2nd ordered request on phone
    And the request payload properties for 2nd ordered request on phone are:
      | up | true |
    And a 3rd ordered GET request to /ios-paid/ecommerce/orders
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    When the 2nd ordered request is executed on phone
    And the shop app shows "We are putting your order together at Hartwell Mission Street"
    And the 3rd ordered request is executed
    Then the response payload properties for 3rd ordered response are:
      | orders[0].totals.total | 1305      |
      | orders[1]              | undefined |

  Scenario: The handheld app reads a customer's code with its camera and takes the item back
    Given the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 3m                |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the scene command is run with 'cut-off.mjs ret-ios --whole'
    And the helper command is run with "show http://127.0.0.1:8790/@ret-ios-phone/ret-ios/ecommerce --as key-ada-5d0c81f3 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-ios-1 --picture acceptance/compositions/ret-ios.png"
    And the phone service with the following properties:
      | url | http://127.0.0.1:8793 |
    And the handheld ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location, camera                               |
    And the handheld app's camera sees compositions/ret-ios.png
    And the handheld app is opened with the "appd-screen://open?at=${sys:host.url}/ret-ios/store-001/handheld&session=key-maya-70c3e9d2&scopes=store-001,ecommerce&edge=8793" link
    And the handheld app shows "No orders waiting"
    And the appd command is run with 'enrol ret-ios ret-ios-127-0-0-1-8787-enrolled --node http://127.0.0.1:8793 --scopes store-001,ecommerce'
    And a POST request to /_edge/nodes/ret-ios-127-0-0-1-8787-enrolled/sync on phone
    And the request is executed on phone
    And a 2nd ordered POST request to /_edge/nodes/ret-ios-127-0-0-1-8787-enrolled/link on phone
    And a request payload using an application/json empty content template for 2nd ordered request on phone
    And the request payload properties for 2nd ordered request on phone are:
      | up | false |
    And the 2nd ordered request is executed on phone
    And the "Returns" button is tapped in the handheld app
    And the "Scan the order code" button is tapped in the handheld app
    And the handheld app shows "Return from order HW-21490"
    When the "Take it back" button is tapped in the handheld app
    Then the handheld app shows "Taken back. $13.05 goes back to them as soon as the store is online."
    And the handheld app shows "Offline. 1 change will be sent when you are back."

  Scenario: The shop app shows who its owner is and what they want to bring back
    Given the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 3m                |
    And the scene command is run with 'cut-off.mjs ret-app --whole'
    And the phone service with the following properties:
      | url | http://127.0.0.1:8794 |
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location                                       |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ret-app/ecommerce/shop/order/HW-21490&session=key-ada-5d0c81f3&edge=8794" link
    And the shop app shows "Order HW-21490"
    And a POST request to /_edge/nodes/ret-app-127-0-0-1-8787/sync on phone
    And the request is executed on phone
    And a 2nd ordered POST request to /_edge/nodes/ret-app-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for 2nd ordered request on phone
    And the request payload properties for 2nd ordered request on phone are:
      | up | false |
    And the 2nd ordered request is executed on phone
    And the "Return Matte Stoneware Mug" button is scrolled into view in the shop app
    When the "Return Matte Stoneware Mug" button is tapped in the shop app
    Then the shop app shows "Show this to a member of staff at Hartwell Mission Street."
    And the "Your code" image is shown in the shop app

  Scenario: The shop app reads the store's signed receipt with its camera and keeps it
    Given the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 3m                |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the scene command is run with 'cut-off.mjs ret-keep --whole'
    And the phone service with the following properties:
      | url | http://127.0.0.1:8795 |
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location, camera                               |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ret-keep/ecommerce/shop/order/HW-21490&session=key-ada-5d0c81f3&edge=8795" link
    And the shop app shows "Order HW-21490"
    And a POST request to /_edge/nodes/ret-keep-127-0-0-1-8787/sync on phone
    And the request is executed on phone
    And the helper command is run with "show http://127.0.0.1:8795/@ret-keep-127-0-0-1-8787/ret-keep/ecommerce http://127.0.0.1:8790/@ret-keep-hand/ret-keep/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-keep-1"
    And a POST request to /@ret-keep-hand/ret-keep/store-001/returns on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 1        |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for request on edge
    And the request header x-appd-presented is 'ret-keep-1' for request on edge
    And the request is executed on edge
    And the helper command is run with 'slip http://127.0.0.1:8790/@ret-keep-hand/ret-keep/store-001 --id ret-keep-1 --as key-maya-70c3e9d2 --picture acceptance/compositions/ret-keep.png'
    And the shop app's camera sees compositions/ret-keep.png
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ret-keep/ecommerce/shop/order/HW-21490&session=key-ada-5d0c81f3&edge=8795" link
    And the "Show what this is made of" button is scrolled into view in the shop app
    And the "Return Matte Stoneware Mug" button is tapped in the shop app
    When the "Read their receipt" button is tapped in the shop app
    Then the shop app shows "1 × Matte Stoneware Mug taken back. $13.05 goes back the way you paid as soon as the store is online."
    And the shop app shows "Signed by ret-keep-hand."

  Scenario: A shopper's iOS app hears that their order is ready while it is open
    Given a PUT request to /_admin/apps/ios-told/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /ios-told/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /ios-told/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /ios-told/ecommerce/checkout/acct_7f3a9c2e41b8d605
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | ios-told-1       |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
      | customer.name  | Ada Lovelace     |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And the 4th ordered request is executed
    And a 5th ordered POST request to /ios-told/store-001/pick/ios-told-1
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload property code is '"0490001000077"' for 5th ordered request
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request
    And the 5th ordered request is executed
    And a 6th ordered POST request to /ios-told/store-001/fulfillment/ios-told-1/ready
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location                                       |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ios-told/ecommerce/shop/order/ios-told-1&session=key-ada-5d0c81f3&edge=8799" link
    And the shop app shows "We are putting your order together at Hartwell Mission Street"
    When the 6th ordered request is executed
    Then within 1s the shop app shows "Code ios-told-1"

  Scenario: A shopper's iOS app hears that their order is ready after its connection came back
    Given a PUT request to /_admin/apps/ios-ready/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /ios-ready/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /ios-ready/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /ios-ready/ecommerce/checkout/acct_7f3a9c2e41b8d605
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | ios-ready-1      |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
      | customer.name  | Ada Lovelace     |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And the 4th ordered request is executed
    And a 5th ordered POST request to /ios-ready/store-001/pick/ios-ready-1
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload property code is '"0490001000077"' for 5th ordered request
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request
    And the 5th ordered request is executed
    And a 6th ordered POST request to /ios-ready/store-001/fulfillment/ios-ready-1/ready
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request
    And the phone service with the following properties:
      | url | http://127.0.0.1:8798 |
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location                                       |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ios-ready/ecommerce/shop/order/ios-ready-1&session=key-ada-5d0c81f3&edge=8798" link
    And the shop app shows "We are putting your order together at Hartwell Mission Street"
    And a POST request to /_edge/nodes/ios-ready-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for request on phone
    And the request payload properties for request on phone are:
      | up | false |
    And the request is executed on phone
    And the shop app shows "Offline"
    And a 2nd ordered POST request to /_edge/nodes/ios-ready-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for 2nd ordered request on phone
    And the request payload properties for 2nd ordered request on phone are:
      | up | true |
    And the 2nd ordered request is executed on phone
    When the 6th ordered request is executed
    Then within 1s the shop app shows "Code ios-ready-1"
