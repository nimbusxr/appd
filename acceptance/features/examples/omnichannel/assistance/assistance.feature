Feature: Call for assistance
  A shopper in a store asks for help with something, and a conversation opens between them and
  the store's staff: from a button on the product, or by asking their own assistant, which uses
  the shop's call_for_assistance tool (features/appd/assistants). The staff see the call on their
  handhelds, and the shopper sees who is coming.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A shopper calls for assistance, and is told the staff know
    Given a PUT request to /_admin/apps/assist-answer/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /assist-answer/ecommerce/assist
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | reference | assist-answer-1         |
      | sku       | backpack                |
      | store     | store-001               |
      | storeName | Hartwell Mission Street |
    And the request header authorization is 'Bearer key-bob-92ae4b17' for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | id               | assist-answer-1                                           |
      | status           | open                                                      |
      | customer.name    | Bob Marsh                                                 |
      | messages[0].text | Can someone help me with the Everyday Backpack?           |
      | messages[1].from | store                                                     |
      | messages[1].text | We have told the staff. Someone will be with you shortly. |

  Scenario: A member of staff says they are coming, and the shopper sees who
    Given a PUT request to /_admin/apps/assist-coming/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /assist-coming/ecommerce/assist
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | reference | assist-coming-1         |
      | sku       | boots                   |
      | store     | store-001               |
      | storeName | Hartwell Mission Street |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /assist-coming/store-001/calls/assist-coming-1/coming
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And a 4th ordered GET request to /assist-coming/ecommerce/assist/assist-coming-1
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 3rd ordered response status code is 200
    And the response payload properties for 4th ordered response are:
      | status           | coming         |
      | staff            | Maya Ortiz     |
      | messages[2].who  | Maya Ortiz     |
      | messages[2].text | I'm on my way. |

  Scenario: A call cannot be had by naming someone else's
    Given a PUT request to /_admin/apps/assist-theirs/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /assist-theirs/ecommerce/assist
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | reference | assist-theirs-1         |
      | sku       | boots                   |
      | store     | store-001               |
      | storeName | Hartwell Mission Street |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /assist-theirs/ecommerce/assist
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | reference | assist-theirs-1         |
      | sku       | backpack                |
      | store     | store-001               |
      | storeName | Hartwell Mission Street |
    And the request header authorization is 'Bearer key-bob-92ae4b17' for 3rd ordered request
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 409
    And the response payload property error.message is "call for assistance assist-theirs-1 is someone else's" for 3rd ordered response

  Scenario: A call the shopper's assistant opened is on the product, with the way to it
    Given a PUT request to /_admin/apps/assist-shown/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /assist-shown/ecommerce/_tools/shop/call_for_assistance
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | store     | store-001               |
      | storeName | Hartwell Mission Street |
      | sku       | boots                   |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And the shop web app with the following properties:
      | url                                                    | ${sys:host.url}/assist-shown/ecommerce |
      | device                                                 | iPhone 15                              |
      | location                                               | 37.76515, -122.41962                   |
      | permissions                                            | geolocation                            |
      | local storage.appd:assist-shown/ecommerce/shop:session | key-ada-5d0c81f3                       |
    And the "/shop/product/boots" page is opened
    And the page shows "You called for assistance. The staff have been told."
    When the "See your call" link is clicked
    Then the page shows "We have told the staff. Someone will be with you shortly."
