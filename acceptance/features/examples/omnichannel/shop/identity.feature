Feature: Who is asking, and what is theirs
  The login team's component is the scope's identity: the router asks it whose session a
  request carries, and tells every component it reaches. No component is told who someone is
  by the request itself. What is stored for a person (a bag, their orders, what was sent to
  them) is stored under the id their session stands for: never a name, never an email.

  Customers say who they are at a provider outside, on its page, and come back from there. The
  shop has no password of theirs, no field for one, and nothing that takes one.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A visitor who has not signed in is given a session of their own
    Given a PUT request to /_admin/apps/who-visitor/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered GET request to /who-visitor/ecommerce/shop
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload property who is null for 2nd ordered response
    And the response payload property session.token matches ^visitor-[0-9a-f]{64}$ for 2nd ordered response

  Scenario: A bag is stored under its shopper's id and is nobody else's to read
    Given a PUT request to /_admin/apps/who-bag/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /who-bag/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku | tee |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered GET request to /who-bag/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-bob-92ae4b17' for 3rd ordered request
    And a 4th ordered GET request to /_admin/apps/who-bag/entities/ecommerce/cart/acct_7f3a9c2e41b8d605
    And a 5th ordered GET request to /_admin/apps/who-bag/entities/ecommerce/cart/ada@example.com
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 3rd ordered response status code is 403
    And the response payload property error.message is "that bag is someone else's" for 3rd ordered response
    And the response payload property owner.artifact is 'cart@1.0.0' for 4th ordered response
    And the response payload property owner is null for 5th ordered response

  Scenario: Nobody has a bag without a session
    Given a PUT request to /_admin/apps/who-nobody/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /who-nobody/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku | tee |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 401
    And the response payload property error.message is 'a bag belongs to someone: start a session first' for 2nd ordered response

  Scenario: An order is its customer's to read
    Given a PUT request to /_admin/apps/who-order/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /who-order/ecommerce/inventory/online/tee
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | onHand | 10 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /who-order/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku | tee |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /who-order/ecommerce/checkout/acct_7f3a9c2e41b8d605
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | theirs-1              |
      | fulfillment    | shipping              |
      | payment.method | card                  |
      | customer.id    | acct_c41d0e97a2365bf8 |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And the 4th ordered request is executed
    And a 5th ordered GET request to /who-order/ecommerce/orders/theirs-1
    And the request header authorization is 'Bearer key-bob-92ae4b17' for 5th ordered request
    And a 6th ordered GET request to /who-order/ecommerce/orders
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 6th ordered request
    And a 7th ordered GET request to /who-order/ecommerce/orders
    And the request header authorization is 'Bearer key-bob-92ae4b17' for 7th ordered request
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    Then the response payload property customer.id is 'acct_7f3a9c2e41b8d605' for 4th ordered response
    And the 5th ordered response status code is 404
    And the response payload property orders[0].id is 'theirs-1' for 6th ordered response
    And the response payload property orders is '[]' for 7th ordered response

  Scenario: Whoever comes back with a sign-in that somebody else began is signed in as nobody
    Given a PUT request to /_admin/apps/who-another/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /who-another/ecommerce/sessions
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | came.at         | http://127.0.0.1:8787/who-another/ecommerce/shop |
      | came.said.code  | their-code                                       |
      | came.said.state | 1798300800000-theirs.theirs                      |
    And the request header authorization is 'Bearer visitor-0000000000000000000000000000000000000000000000000000000000000001' for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 401
    And the response payload property error.why is 'state' for 2nd ordered response
    And the response payload property token is undefined for 2nd ordered response

  Scenario: Someone new comes from the provider and has an account
    Given a PUT request to /_admin/apps/who-joins/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop web app with the following properties:
      | url | ${sys:host.url}/who-joins/ecommerce |
    And the "/shop/account" page is opened
    And the "Sign in or create an account" button is clicked
    And the "Email Address" field is filled with "grace@example.com"
    And the "Password" field is filled with "nanoseconds"
    When the "Login" button is clicked
    Then the "Grace" link is shown
    And the "Orders" link is shown

  Scenario: Whoever comes from the provider again has the account they had
    Given a PUT request to /_admin/apps/who-returns/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop web app with the following properties:
      | url | ${sys:host.url}/who-returns/ecommerce |
    And the "/shop/product/mug" page is opened
    And the "Sign in" link is clicked
    And the "Sign in or create an account" button is clicked
    And the "Email Address" field is filled with "grace@example.com"
    And the "Password" field is filled with "nanoseconds"
    And the "Login" button is clicked
    And the "Grace" link is shown
    And the "/shop/product/mug" page is opened
    And the "Add Matte Stoneware Mug to bag" button is clicked
    And the "Bag (1)" link is shown
    And the "Grace" link is clicked
    And the "Sign out" button is clicked
    And the "Bag" link is shown
    And the "Sign in" link is clicked
    And the "Sign in or create an account" button is clicked
    And the "Email Address" field is filled with "grace@example.com"
    And the "Password" field is filled with "nanoseconds"
    When the "Login" button is clicked
    Then the "Grace" link is shown
    And the "Bag (1)" link is shown

  Scenario: Nothing in a store's scope answers someone who has not signed in
    Given a PUT request to /_admin/apps/who-store/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered GET request to /who-store/store-001/inventory/mug
    And a 3rd ordered GET request to /who-store/store-001/inventory/mug
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And a 4th ordered GET request to /who-store/store-001/inventory/mug
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 2nd ordered response status code is 401
    And the response payload property error.code is 'SIGN_IN' for 2nd ordered response
    And the 3rd ordered response status code is 200
    And the response payload property location is 'store-001' for 3rd ordered response
    And the 4th ordered response status code is 401

  @asvs:10.4.9
  Scenario: Someone sees which assistants they let in, and disconnects one
    Given a PUT request to /_admin/apps/shop-assistants/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the helper command is run with "let-in shop-assistants/ecommerce/shop --as key-ada-5d0c81f3 --grant grant-shop-assistants"
    And the assistant token with the following properties:
      | key             | ${sys:mcp.key}                                      |
      | claim.iss       | ${sys:host.url}/shop-assistants                     |
      | claim.aud       | ${sys:host.url}/shop-assistants/ecommerce/_mcp/shop |
      | claim.sub       | acct_7f3a9c2e41b8d605                               |
      | claim.scope     | read                                                |
      | claim.grant     | grant-shop-assistants                               |
      | claim.client_id | ${sys:assistant.client}                             |
    And a 2nd ordered GET request to /shop-assistants/ecommerce/tools/shop
    And the request is authorized with the assistant token for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered GET request to /shop-assistants/ecommerce/tools/shop
    And the request is authorized with the assistant token for 3rd ordered request
    And the shop web app with the following properties:
      | url                                                       | ${sys:host.url}/shop-assistants/ecommerce |
      | local storage.appd:shop-assistants/ecommerce/shop:session | key-ada-5d0c81f3                          |
    And the "/shop/account" page is opened
    And the page shows "Your assistants"
    And the page shows "assistant.localhost:8086, connected"
    When the "Disconnect Test Assistant" button is clicked
    And the page does not show "Your assistants"
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the 3rd ordered response status code is 401
