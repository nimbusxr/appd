Feature: A browser goes on working when it cannot reach the origin
  A browser is a device. What may be on any device is in it too: the same components, run by the
  browser itself, against a copy of what the person's own reads touch. A page opens again with no
  connection, says that it has none, and keeps what is done until it is back. A team writes nothing
  for it that it does not write for a phone.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A page opens again with no connection
    Given a PUT request to /_admin/apps/web-off-page/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop web app with the following properties:
      | url | ${sys:host.url}/web-off-page/ecommerce |
    And the "/shop/product/mug" page is opened
    And within 30s the page shows "Works without a connection."
    And the browser is offline
    When the page is reloaded
    Then the page shows "Offline. This device goes on working."
    And the page shows "Matte Stoneware Mug"
    And the page shows "$12.00"

  Scenario: What is put in the bag with no connection is there after the page is opened anew, and at the origin once it is back
    Given a PUT request to /_admin/apps/web-off-bag/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /web-off-bag/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | onHand | 10 |
    And the 2nd ordered request is executed
    And the shop web app with the following properties:
      | url                                                   | ${sys:host.url}/web-off-bag/ecommerce |
      | local storage.appd:web-off-bag/ecommerce/shop:session | key-ada-5d0c81f3                      |
    And the "/shop/product/mug" page is opened
    And within 30s the page shows "Works without a connection."
    And the browser is offline
    And the "Add Matte Stoneware Mug to bag" button is clicked
    And within 15s the page shows "Offline. 1 change will be sent when you are back."
    And the "/shop/bag" page is opened
    And the page shows "Matte Stoneware Mug"
    And a 3rd ordered GET request to /web-off-bag/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    When the browser is online
    And within 30s the page shows "Works without a connection."
    And the 3rd ordered request is executed
    Then the response payload properties for 3rd ordered response are:
      | lines[0].sku      | mug |
      | lines[0].quantity | 1   |
    And the "Bag (1)" link is shown

  Scenario: A screen that is not in the browser says that it needs a connection, and what is around it stays
    Given a PUT request to /_admin/apps/web-off-part/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop web app with the following properties:
      | url                                                    | ${sys:host.url}/web-off-part/ecommerce |
      | local storage.appd:web-off-part/ecommerce/shop:session | key-ada-5d0c81f3                       |
    And the "/shop" page is opened
    And within 30s the page shows "Works without a connection."
    And the browser is offline
    When the "/shop/checkout" page is opened
    Then the page shows "This needs a connection. It will be here when you are back."
    And the page shows "Offline. This device goes on working."
    And the "Outdoors" link is shown

  Scenario: What is on the page when the connection goes stays on it
    Given a PUT request to /_admin/apps/web-off-stays/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop web app with the following properties:
      | url | ${sys:host.url}/web-off-stays/ecommerce |
    And the "/shop/product/mug" page is opened
    And within 30s the page shows "Works without a connection."
    And the "Ask Hartwell" field is filled with "Does it go into the dishwasher?"
    When the browser is offline
    Then within 30s the page shows "Offline. This device goes on working."
    And the "Ask Hartwell" field has the value "Does it go into the dishwasher?"

  Scenario: What may not be on any device is not in a browser, and says so
    Given a PUT request to /_admin/apps/web-off-refused/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop web app with the following properties:
      | url | ${sys:host.url}/web-off-refused/store-001 |
    And the "/register" page is opened
    And the page shows "PIN"
    And within 30s the browser sent a GET request to "${sys:host.url}/_edge/nodes/browser"
    And the browser is offline
    When the page is reloaded
    Then the page shows "This needs a connection. It will be here when you are back."
    And the page does not show "PIN"
