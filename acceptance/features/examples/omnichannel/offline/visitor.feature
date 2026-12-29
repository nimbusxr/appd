Feature: A visitor and a customer with no connection
  Customers sign in at a provider outside, and nobody can be asked there with no connection. Whoever is signed in
  stays signed in, a visitor keeps the bag they had, and signing in says that it takes a connection.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A visitor with no connection keeps their bag, and is told that signing in takes one
    Given a PUT request to /_admin/apps/off-visitor/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /off-visitor/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | onHand | 10 |
    And the 2nd ordered request is executed
    And the shop web app with the following properties:
      | url | ${sys:host.url}/off-visitor/ecommerce |
    And the "/shop/product/mug" page is opened
    And within 30s the page shows "Works without a connection."
    And the "Add Matte Stoneware Mug to bag" button is clicked
    And the "Bag (1)" link is shown
    And the "/shop/bag" page is opened
    And within 30s the page shows "Works without a connection."
    And the browser is offline
    When the "/shop/account" page is opened
    And the page shows "This needs a connection. It will be here when you are back."
    And the "/shop/bag" page is opened
    Then the page shows "Matte Stoneware Mug"
    And the "Bag (1)" link is shown

  Scenario: Whoever signed in is still signed in with no connection
    Given a PUT request to /_admin/apps/off-customer/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop web app with the following properties:
      | url | ${sys:host.url}/off-customer/ecommerce |
    And the "/shop/account" page is opened
    And the "Sign in or create an account" button is clicked
    And the "Email Address" field is filled with "ada@example.com"
    And the "Password" field is filled with "lovelace-1843"
    And the "Login" button is clicked
    And the "Ada" link is shown
    And the "/shop/product/mug" page is opened
    And within 30s the page shows "Works without a connection."
    And the browser is offline
    When the "/shop/product/mug" page is opened
    And the page shows "Offline. This device goes on working."
    And the "Add Matte Stoneware Mug to bag" button is clicked
    Then the "Orders" link is shown
    And the "Bag (1)" link is shown
