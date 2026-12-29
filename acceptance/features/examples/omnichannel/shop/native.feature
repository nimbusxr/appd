@ios
Feature: The same screens in a native app
  A panel is a description and never markup or script, so a client that is no browser can draw
  it. The iOS app in examples/omnichannel/ios knows no component and no business: it asks a shell what a
  screen is made of, as the page does, and draws the answer with the device's own controls: a
  tab bar from the ways in, a camera for a scan, a scene in three dimensions for a map. So what
  a team installs is in the app a moment later, with no release of the app.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A shopper buys something to collect, in the iOS app
    Given a PUT request to /_admin/apps/ios-buy/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /ios-buy/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered GET request to /ios-buy/store-001/inventory/mug
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location                                       |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ios-buy/ecommerce/shop/product/mug&session=key-ada-5d0c81f3" link
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the "Bag (1)" button is shown in the shop app
    And the "Bag (1)" button is tapped in the shop app
    And the "Check out" button is tapped in the shop app
    And the "Pick up at Hartwell Mission Street, Free" button is tapped in the shop app
    When the "Place order" button is tapped in the shop app
    And the shop app shows "We are putting your order together at Hartwell Mission Street"
    And the 3rd ordered request is executed
    And the "Charged to your card" element is scrolled into view in the shop app
    Then the shop app shows "Charged to your card"
    And the shop app shows "$13.05"
    And the response payload properties for 3rd ordered response are:
      | onHand   | 5 |
      | reserved | 1 |

  Scenario: A visitor signs in at the provider from the iOS app, and their bag comes with them
    Given a PUT request to /_admin/apps/ios-signs-in/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /ios-signs-in/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | onHand | 10 |
    And the 2nd ordered request is executed
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location                                       |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ios-signs-in/ecommerce/shop/product/mug" link
    And the "Add Matte Stoneware Mug to bag" button is tapped in the shop app
    And the "Bag (1)" button is shown in the shop app
    And the "Bag (1)" button is tapped in the shop app
    And the "Check out" button is tapped in the shop app
    And the "Sign in to check out" button is tapped in the shop app
    And the "Sign in or create an account" button is tapped in the shop app
    And the shop app's dialog is accepted
    And the "Email Address" field is tapped in the shop app
    And the "Email Address" field in the shop app is filled with "ada@example.com"
    And the "Password" field in the shop app is filled with "lovelace-1843"
    When the "Login" button is tapped in the shop app
    Then the shop app shows "How would you like to get it?"
    And the "Bag (1)" button is shown in the shop app
    And the "Ada" button is shown in the shop app

  Scenario: A team's panel appears in the open iOS app when its component is installed
    Given a PUT request to /_admin/apps/ios-panel/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered DELETE request to /_admin/apps/ios-panel/scopes/ecommerce/components/inventory-ui
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /ios-panel/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | onHand | 10 |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /_admin/apps/ios-panel/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | artifact | inventory-ui@1.0.0 |
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location                                       |
      | location    | 37.80000, -122.41000                           |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ios-panel/ecommerce/shop/product/mug" link
    And the shop app shows "Matte Stoneware Mug"
    And the shop app does not show "In stock and ready to ship"
    And the "Show what this is made of" button is scrolled into view in the shop app
    When the 4th ordered request is executed
    Then the shop app shows "In stock and ready to ship"

  Scenario: The iOS app becomes the store's while the phone is inside it
    Given a PUT request to /_admin/apps/ios-inside/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /ios-inside/store-001/inventory/backpack/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 6 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | location    | 37.76515, -122.41962                           |
      | permissions | location                                       |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ios-inside/ecommerce/shop/product/backpack" link
    And the shop app shows "In store · Hartwell Mission Street"
    And the "Show me the way" button is scrolled into view in the shop app
    And the shop app shows "Aisle B3 · 6 on the shelf"
    When the "Show me the way" button is tapped in the shop app
    Then the shop app shows "Aisle B3 · about 5 m"
    And the "Map of Hartwell Mission Street" element is shown in the shop app
    And the "Scan a shelf tag" button is shown in the shop app

  @duo
  Scenario: On a folding phone that is opened, all of the sheet that scans a code is in sight
    Given a PUT request to /_admin/apps/ios-opened/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the handheld ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone Duo                                     |
      | permissions | location, camera                               |
    And the handheld app's camera sees ../examples/omnichannel/media/originals/backpack.jpg
    And the handheld app is opened with the "appd-screen://open?at=${sys:host.url}/ios-opened/store-001/handheld/returns&session=key-maya-70c3e9d2" link
    And the "Scan the order code" button is tapped in the handheld app
    And the "Use code" button is shown in the handheld app
    When the handheld app's phone is unfolded
    Then the "Cancel" button is shown in the handheld app
    And the "Use code" button is shown in the handheld app
    And the "Code" field is shown in the handheld app
    And the handheld app shows "Point the camera at the code, or type it."

  @ios-18
  Scenario: A sale is rung up at the register in the iOS app, on a tablet
    Given a PUT request to /_admin/apps/ios-pos/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /ios-pos/store-001/inventory/tee/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /ios-pos/store-001/registers/pos-1/open
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /ios-pos/store-001/inventory/tee
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request
    And the register ios app with the following properties:
      | app    | ../examples/omnichannel/ios/build/Hartwell.app |
      | device | iPad mini (A17 Pro), iOS 18.1                  |
    And the register app is opened with the "appd-screen://open?at=${sys:host.url}/ios-pos/store-001/register&session=key-maya-70c3e9d2" link
    And the register app shows "Ready for the next customer"
    And the "Add Everyday Crew Tee" button is tapped in the register app
    And the register app shows "$27.18"
    When the "Take payment" button is tapped in the register app
    And the register app shows "This shift: 1 sales, $27.18"
    And the 4th ordered request is executed
    Then the register app shows "Ready for the next customer"
    And the response payload property onHand is '4' for 4th ordered response

  Scenario: Staff sign in with a badge in the iOS app, and nothing is shown before
    Given a PUT request to /_admin/apps/ios-badge/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the handheld ios app with the following properties:
      | app    | ../examples/omnichannel/ios/build/Hartwell.app |
      | device | iPhone 17                                      |
    And the handheld app is opened with the "appd-screen://open?at=${sys:host.url}/ios-badge/store-001/handheld" link
    And the handheld app shows "Start your shift"
    And the handheld app does not show "Pickup orders"
    And the "Badge number" field in the handheld app is filled with '"1001"'
    And the "PIN" field in the handheld app is filled with '"2468"'
    When the "Sign in" button is tapped in the handheld app
    Then the handheld app shows "Pickup orders"
    And the handheld app shows "No orders waiting"

  Scenario: One panel's description is what the iOS app is sent to draw it
    Given a PUT request to /_admin/apps/ios-one/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered GET request to /ios-one/ecommerce/shop/product/mug?panel=add-to-bag
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And a 3rd ordered GET request to /ios-one/ecommerce/shop/product/mug?panel=nothing
    And a 4th ordered GET request to /ios-one/ecommerce/shop/product/mug?panel=add-to-bag&part=blocks
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | from                                              | ecommerce/cart-ui                  |
      | team                                              | Cart                               |
      | slot                                              | side                               |
      | blocks[0].blocks[0].column.children[0].text.value | Add to bag                         |
      | blocks[0].blocks[0].column.children[0].label      | Add Matte Stoneware Mug to bag     |
      | blocks[0].blocks[0].column.children[0].press.path | /carts/acct_7f3a9c2e41b8d605/items |
    And the 3rd ordered response status code is 404
    And the response payload property error.message is 'this screen has no panel "nothing"' for 3rd ordered response
    And the response payload properties for 4th ordered response are:
      | [0].blocks[0].column.children[0].text.value     | Add to bag |
      | [0].blocks[0].column.children[0].press.body.sku | mug        |

  Scenario: A shopper asks the shop's assistant in the iOS app, and presses what it offers
    Given a PUT request to /_admin/apps/ios-asks/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /ios-asks/store-001/inventory/boots/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 2 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location                                       |
      | location    | 37.76515, -122.41962                           |
    And the shop app is opened with the "appd-screen://open?at=${sys:host.url}/ios-asks/ecommerce/shop/product/boots&session=key-ada-5d0c81f3" link
    And the "Ask Hartwell" field is scrolled into view in the shop app
    And the "Ask Hartwell" field in the shop app is filled with "Does Mission Street have the Fell walking boots? Can someone bring a pair over?"
    And the "Ask" button is tapped in the shop app
    And the "Yes. Hartwell Mission Street has 2 pairs of the Fell Walking Boots. I can ask someone to bring a pair to you." element is scrolled into view in the shop app
    And the shop app shows "Inventory team's tool"
    And the "Yes, call for assistance" button is scrolled into view in the shop app
    When the "Yes, call for assistance" button is tapped in the shop app
    Then the shop app shows "Done: call for assistance."
    And the shop app does not show "Yes, call for assistance"

  Scenario: Whoever goes on in the iOS app does not wait for the screen they left
    Given a PUT request to /_admin/apps/ios-on/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                                                                                                                                                                            |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                                                                                                               |
      | scopes.main.components.placard.artifact       | roaming-placard@1.0.0                                                                                                                                                                                                     |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Desk"},{"at":"tickets","title":"Open tickets"},{"at":"ticket","title":"The latest"}]                                                                                                               |
      | scopes.main.components.placard.config.ways    | [{"id":"tickets","label":"Tickets","to":"tickets"},{"id":"latest","label":"The latest","to":"ticket"}]                                                                                                                    |
      | scopes.main.components.placard.config.panels  | [{"id":"home","screen":"home","slot":"main","says":"Good morning"},{"id":"tickets","screen":"tickets","slot":"main","says":"One is open"},{"id":"ticket","screen":"ticket","slot":"main","says":"The lift is out again"}] |
    And the request is executed
    And the wire fault proxy with the following properties:
      | url | http://127.0.0.1:8474 |
    And the shop ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location                                       |
    And the shop app is opened with the "appd-screen://open?at=http://127.0.0.1:8806/ios-on/main/desk" link
    And the shop app shows "Good morning"
    And the ios-on connection is slowed by 7s
    When the "Tickets" button is tapped in the shop app
    And the "The latest" button is tapped in the shop app
    Then within 11s the shop app shows "The lift is out again"
