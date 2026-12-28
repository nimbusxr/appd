Feature: A shop made of the teams' own components
  Hartwell's shop is nobody's application. The design system team provides the shell: the
  page, and what things look like. Every other team's component puts its own parts on the
  shell's screens: the catalog team the range, the cart team the bag, the deals team what is
  on this week, the login team who is signed in. What a screen shows is what is installed
  when it is drawn, and an open page follows the composition as it changes.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A visitor's bag comes with them when they sign in
    Given a PUT request to /_admin/apps/shop-bag/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /shop-bag/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | onHand | 10 |
    And the 2nd ordered request is executed
    And the shop web app with the following properties:
      | url | ${sys:host.url}/shop-bag/ecommerce |
    And the "/shop/product/mug" page is opened
    And the "Add Matte Stoneware Mug to bag" button is clicked
    And the page shows "Added to your bag"
    And the "Bag (1)" link is clicked
    And the "Check out" link is clicked
    And the "Sign in to check out" link is clicked
    And the "Email" field is filled with "ada@example.com"
    And the "Password" field is filled with "lovelace-1843"
    When the "Sign in" button is clicked
    Then the page shows "How would you like to get it?"
    And the page shows "Matte Stoneware Mug"
    And the "Ada" link is shown
    And the "Bag (1)" link is shown

  Scenario: A shopper pays for an order to collect, and the store's own panel is on their order
    Given a PUT request to /_admin/apps/shop-order/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /shop-order/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /shop-order/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And the shop web app with the following properties:
      | url                                                  | ${sys:host.url}/shop-order/ecommerce |
      | local storage.appd:shop-order/ecommerce/shop:session | key-ada-5d0c81f3                     |
    And the "/shop/checkout" page is opened
    And the "Pick up at Hartwell Mission Street Free" option is chosen
    When the "Place order" button is clicked
    Then the page shows "Thank you. Your order is placed."
    And the page shows "We are putting your order together at Hartwell Mission Street"
    And the page shows "Charged to your card"
    And the page shows "$13.05"

  Scenario: A declined card leaves the bag as it was
    Given a PUT request to /_admin/apps/shop-declined/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /shop-declined/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | onHand | 10 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /shop-declined/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /shop-declined/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And a 5th ordered GET request to /shop-declined/ecommerce/inventory/online/mug
    And the shop web app with the following properties:
      | url                                                     | ${sys:host.url}/shop-declined/ecommerce |
      | local storage.appd:shop-declined/ecommerce/shop:session | key-ada-5d0c81f3                        |
    And the "/shop/checkout" page is opened
    And the "Mastercard ending 0341 Expires 02/27" option is chosen
    When the "Place order" button is clicked
    And the page shows "Your card was declined."
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the "Place order" button is shown
    And the response payload properties for 4th ordered response are:
      | lines[0].sku      | mug |
      | lines[0].quantity | 1   |
    And the response payload properties for 5th ordered response are:
      | onHand   | 10 |
      | reserved | 0  |

  Scenario: Nobody is sent an order in another way than the one they chose
    Given a PUT request to /_admin/apps/shop-closed/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /shop-closed/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered DELETE request to /_admin/apps/shop-closed/scopes/store-001/components/store-pickup
    And the shop web app with the following properties:
      | url                                                   | ${sys:host.url}/shop-closed/ecommerce |
      | local storage.appd:shop-closed/ecommerce/shop:session | key-ada-5d0c81f3                      |
    And the "/shop/checkout" page is opened
    And the "Pick up at Hartwell Mission Street Free" option is chosen
    And the 3rd ordered request is executed
    And the page does not show "Pick up at Hartwell Mission Street"
    When the "Place order" button is clicked
    Then the page shows "This way of getting your order is not offered any more. Please choose another."
    And the "/shop/checkout" page is shown
    And the page shows "Ship to an address"

  Scenario: A team's panel appears on the open page when its component is installed
    Given a PUT request to /_admin/apps/shop-panel/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered DELETE request to /_admin/apps/shop-panel/scopes/ecommerce/components/inventory-ui
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /shop-panel/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | onHand | 10 |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /_admin/apps/shop-panel/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | artifact | inventory-ui@1.0.0 |
    And the shop web app with the following properties:
      | url | ${sys:host.url}/shop-panel/ecommerce |
    And the "/shop/product/mug" page is opened
    And the page shows "Matte Stoneware Mug"
    And the page does not show "In stock and ready to ship"
    When the 4th ordered request is executed
    Then the page shows "In stock and ready to ship"

  Scenario: A panel leaves the open page with its component, and the others stay
    Given a PUT request to /_admin/apps/shop-leave/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered DELETE request to /_admin/apps/shop-leave/scopes/ecommerce/components/cart-ui
    And the shop web app with the following properties:
      | url | ${sys:host.url}/shop-leave/ecommerce |
    And the "/shop/product/mug" page is opened
    And the "Add Matte Stoneware Mug to bag" button is shown
    When the 2nd ordered request is executed
    Then the "Add Matte Stoneware Mug to bag" button is not shown
    And the "Bag" link is not shown
    And the page shows "Matte Stoneware Mug"
    And the page shows "$12.00"

  Scenario: Whoever is in a department is told so by the way that leads there
    Given a PUT request to /_admin/apps/shop-here/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop web app with the following properties:
      | url | ${sys:host.url}/shop-here/ecommerce |
    And the "/shop/department/outdoors" page is opened
    And the "Outdoors" link has the aria-current attribute "page"
    When the "Clothing" link is clicked
    Then the page shows "Everyday Crew Tee"
    And the "Clothing" link has the aria-current attribute "page"

  Scenario: A deal the deals team installs changes prices and banners on the open page
    Given a PUT request to /_admin/apps/shop-deal/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/shop-deal/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact          | promotion@1.0.0 |
      | name              | winter-sale     |
      | config.label      | Winter Sale     |
      | config.percentOff | 20              |
      | config.department | outdoors        |
    And the shop web app with the following properties:
      | url | ${sys:host.url}/shop-deal/ecommerce |
    And the "/shop/department/outdoors" page is opened
    And the page shows "$18.00"
    And the page does not show "Winter Sale"
    When the 2nd ordered request is executed
    Then the page shows "20% off everything in Outdoors"
    And the page shows "$14.40"
    And the page shows "Winter Sale"
    And the "Shop now" link is shown

  Scenario: The page says which team's component each of its parts is
    Given a PUT request to /_admin/apps/shop-teams/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop web app with the following properties:
      | url | ${sys:host.url}/shop-teams/ecommerce |
    And the "/shop/product/mug" page is opened
    When the "Show what this is made of" button is clicked
    Then the page shows "Catalog team · ecommerce/catalog-ui"
    And the page shows "Cart team · ecommerce/cart-ui"
    And the page shows "Inventory team · ecommerce/inventory-ui"
    And the page shows "Deals team · ecommerce/deals-ui"

  Scenario: Nothing somebody typed is still there for whoever comes after them
    Given a PUT request to /_admin/apps/shop-typed/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop web app with the following properties:
      | url | ${sys:host.url}/shop-typed/ecommerce |
    And the "/shop/account" page is opened
    And the "Email" field is filled with "ada@example.com"
    And the "Password" field is filled with "lovelace-1843"
    And the "Sign in" button is clicked
    And the "Ada" link is clicked
    When the "Sign out" button is clicked
    And the "Sign in" link is clicked
    Then the "Email" field has the value '""'
    And the "Password" field has the value '""'
