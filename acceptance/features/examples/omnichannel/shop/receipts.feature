Feature: A receipt from the POS kept on the customer's phone
  After a sale, the POS shows the sale's receipt as a code. The customer's phone reads it, and
  the sale is theirs from then on: among their orders, with its receipt on their phone, which
  is what staff scan to take something back. A sale is the first reader's, and only theirs.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: The POS shows the code of the receipt of its last sale
    Given a PUT request to /_admin/apps/receipt-last/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /receipt-last/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /receipt-last/store-001/registers/pos-1/open
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /receipt-last/store-001/registers/pos-1/sales
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference       | receipt-last-1                  |
      | lines           | [{"sku": "mug", "quantity": 1}] |
      | tender.type     | cash                            |
      | tender.tendered | 5000                            |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request
    And the 4th ordered request is executed
    And a 5th ordered GET request to /receipt-last/store-001/receipts/last/pos-1
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request
    When the 5th ordered request is executed
    Then the 5th ordered response status code is 200
    And the response payload properties for 5th ordered response are:
      | orderId           | receipt-last-1                                  |
      | code.code.value   | receipt-last-1                                  |
      | code.code.caption | Scan with the Hartwell app to keep your receipt |

  Scenario: A customer keeps the receipt of a sale, and the sale is among their orders
    Given a PUT request to /_admin/apps/receipt-keep/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /receipt-keep/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /receipt-keep/store-001/registers/pos-1/open
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /receipt-keep/store-001/registers/pos-1/sales
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference       | receipt-keep-1                  |
      | lines           | [{"sku": "mug", "quantity": 1}] |
      | tender.type     | cash                            |
      | tender.tendered | 5000                            |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request
    And the 4th ordered request is executed
    And a 5th ordered POST request to /receipt-keep/ecommerce/orders/receipts
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | code | receipt-keep-1 |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 5th ordered request
    And a 6th ordered GET request to /receipt-keep/ecommerce/orders
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 6th ordered request
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    Then the 5th ordered response status code is 200
    And the response payload properties for 5th ordered response are:
      | id          | receipt-keep-1        |
      | channel     | pos                   |
      | customer.id | acct_7f3a9c2e41b8d605 |
    And the response payload property orders[0].id is "receipt-keep-1" for 6th ordered response

  Scenario: A receipt someone has kept cannot be kept by anyone else
    Given a PUT request to /_admin/apps/receipt-theirs/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /receipt-theirs/store-001/inventory/mug/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /receipt-theirs/store-001/registers/pos-1/open
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /receipt-theirs/store-001/registers/pos-1/sales
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference       | receipt-theirs-1                |
      | lines           | [{"sku": "mug", "quantity": 1}] |
      | tender.type     | cash                            |
      | tender.tendered | 5000                            |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request
    And the 4th ordered request is executed
    And a 5th ordered POST request to /receipt-theirs/ecommerce/orders/receipts
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | code | receipt-theirs-1 |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 5th ordered request
    And the 5th ordered request is executed
    And a 6th ordered POST request to /receipt-theirs/ecommerce/orders/receipts
    And a request payload using an application/json empty content template for 6th ordered request
    And the request payload properties for 6th ordered request are:
      | code | receipt-theirs-1 |
    And the request header authorization is 'Bearer key-bob-92ae4b17' for 6th ordered request
    When the 6th ordered request is executed
    Then the 6th ordered response status code is 409
    And the response payload property error.message is "that receipt is someone else's" for 6th ordered response
