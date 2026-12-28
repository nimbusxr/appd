Feature: The shop becomes the store's while a shopper is inside it
  The store experience team's component runs in the store's scope and puts its panels on the
  shop's screens, which belong to another scope. Each of them answers only for someone whose
  own device says they are inside the store: there they are told where they are, which aisle
  a thing is in, how many are on the shelf and the way to it. Nothing switches a mode on.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A shopper inside the store is told the aisle, the shelf count and the way
    Given a PUT request to /_admin/apps/mode-inside/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /mode-inside/store-001/inventory/backpack/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 6 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And the shop web app with the following properties:
      | url         | ${sys:host.url}/mode-inside/ecommerce |
      | device      | iPhone 15                             |
      | location    | 37.76515, -122.41962                  |
      | permissions | geolocation                           |
    And the "/shop/product/backpack" page is opened
    And the page shows "In store · Hartwell Mission Street"
    And the page shows "Aisle B3 · 6 on the shelf"
    When the "Show me the way" link is clicked
    Then the page shows "Everyday Backpack"
    And the page shows "Aisle B3 · about 5 m"
    And the "Scan a shelf tag" button is shown

  Scenario: A shopper somewhere else sees nothing of the store
    Given a PUT request to /_admin/apps/mode-outside/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop web app with the following properties:
      | url         | ${sys:host.url}/mode-outside/ecommerce |
      | device      | iPhone 15                              |
      | location    | 40.71280, -74.00600                    |
      | permissions | geolocation                            |
    When the "/shop/product/backpack" page is opened
    Then the page shows "Everyday Backpack"
    And the "Add Everyday Backpack to bag" button is shown
    And the page does not show "In store"
    And the page does not show "Aisle B3"
    And the "Store map" link is not shown

  Scenario: The store's panels leave a shopper's screen with the store's component
    Given a PUT request to /_admin/apps/mode-removed/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered DELETE request to /_admin/apps/mode-removed/scopes/store-001/components/store-guide
    And the shop web app with the following properties:
      | url         | ${sys:host.url}/mode-removed/ecommerce |
      | device      | iPhone 15                              |
      | location    | 37.76515, -122.41962                   |
      | permissions | geolocation                            |
    And the "/shop" page is opened
    And the page shows "Find anything on the store map"
    And the page shows "In store · Hartwell Mission Street"
    When the 2nd ordered request is executed
    Then the page does not show "Find anything on the store map"
    And the page does not show "In store · Hartwell Mission Street"
    And the page shows "Shop by department"

  Scenario: The store's floor plan is open to anyone, and says where a place on the earth is in it
    Given a PUT request to /_admin/apps/mode-plan/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered GET request to /mode-plan/store-001/floor?lat=37.7651498&lng=-122.4195773
    And a 3rd ordered GET request to /mode-plan/store-001/floor?lat=37.7650457&lng=-122.4196
    And a 4th ordered GET request to /mode-plan/store-001/beacons
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | name       | Hartwell Mission Street |
      | floor.w    | 30                      |
      | door.x     | 15                      |
      | at.inside  | true                    |
      | at.nearest | B3                      |
    And the response payload properties for 3rd ordered response are:
      | at.inside | false |
    And the response payload properties for 4th ordered response are:
      | beacons[0].id | door |
      | beacons[0].x  | 15   |
