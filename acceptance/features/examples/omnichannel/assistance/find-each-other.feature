Feature: The shopper and the one on the way find each other
  While someone is on the way to a shopper who called for assistance, each sees the other on the
  store's floor: the shopper on their phone, the member of staff on their handheld, with the way
  between them. Each device says where it is only while the call is open on it, and the call
  keeps the two positions, for those two only, until the member of staff is with the shopper.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: The one on the way sees where the shopper is, and the way to them
    Given a PUT request to /_admin/apps/meet-staff/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /meet-staff/ecommerce/assist
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | reference | meet-staff-1            |
      | sku       | boots                   |
      | store     | store-001               |
      | storeName | Hartwell Mission Street |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /meet-staff/store-001/calls/meet-staff-1/coming
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And the 3rd ordered request is executed
    And the shop web app with the following properties:
      | url                                                  | ${sys:host.url}/meet-staff/ecommerce |
      | device                                               | iPhone 15                            |
      | location                                             | 37.76515, -122.41962                 |
      | permissions                                          | geolocation                          |
      | local storage.appd:meet-staff/ecommerce/shop:session | key-ada-5d0c81f3                     |
    And the "/shop/assist/meet-staff-1" page of the shop web app is opened
    And the page shows "The store's staff can see where you are in the store until someone is with you."
    And the handheld web app with the following properties:
      | url                                                      | ${sys:host.url}/meet-staff/store-001 |
      | device                                                   | iPhone 15                            |
      | location                                                 | 37.76520, -122.41955                 |
      | permissions                                              | geolocation                          |
      | local storage.appd:meet-staff/store-001/handheld:session | key-maya-70c3e9d2                    |
    When the "/handheld/call/meet-staff-1" page of the handheld web app is opened
    Then the page shows "Ada Lovelace · about 12 m away"
    And the page shows "Ada Lovelace can see where you are until you are with them."

  Scenario: The shopper sees who is coming, and where they are
    Given a PUT request to /_admin/apps/meet-shopper/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /meet-shopper/ecommerce/assist
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | reference | meet-shopper-1          |
      | sku       | boots                   |
      | store     | store-001               |
      | storeName | Hartwell Mission Street |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /meet-shopper/store-001/calls/meet-shopper-1/coming
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And the 3rd ordered request is executed
    And the handheld web app with the following properties:
      | url                                                        | ${sys:host.url}/meet-shopper/store-001 |
      | device                                                     | iPhone 15                              |
      | location                                                   | 37.76520, -122.41955                   |
      | permissions                                                | geolocation                            |
      | local storage.appd:meet-shopper/store-001/handheld:session | key-maya-70c3e9d2                      |
    And the "/handheld/call/meet-shopper-1" page of the handheld web app is opened
    And the page shows "Ada Lovelace can see where you are until you are with them."
    And the shop web app with the following properties:
      | url                                                    | ${sys:host.url}/meet-shopper/ecommerce |
      | device                                                 | iPhone 15                              |
      | location                                               | 37.76515, -122.41962                   |
      | permissions                                            | geolocation                            |
      | local storage.appd:meet-shopper/ecommerce/shop:session | key-ada-5d0c81f3                       |
    When the "/shop/assist/meet-shopper-1" page of the shop web app is opened
    Then the page shows "Maya Ortiz is on the way."
    And the page shows "Maya Ortiz · about 12 m away"

  Scenario: Once the member of staff is with the shopper, where they were is gone
    Given a PUT request to /_admin/apps/meet-with/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /meet-with/ecommerce/assist
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | reference | meet-with-1             |
      | sku       | boots                   |
      | store     | store-001               |
      | storeName | Hartwell Mission Street |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /meet-with/store-001/calls/meet-with-1/coming
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /meet-with/ecommerce/assist/meet-with-1/here
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | lat | 37.76515   |
      | lng | -122.41962 |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    And the 4th ordered request is executed
    And a 5th ordered POST request to /meet-with/store-001/calls/meet-with-1/here
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | lat | 37.7652    |
      | lng | -122.41955 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 5th ordered request
    And the 5th ordered request is executed
    And a 6th ordered POST request to /meet-with/store-001/calls/meet-with-1/with
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request
    And a 7th ordered GET request to /meet-with/ecommerce/assist/meet-with-1
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 7th ordered request
    When the 6th ordered request is executed
    And the 7th ordered request is executed
    Then the 5th ordered response status code is 200
    And the response payload properties for 5th ordered response are:
      | where.shopper.lat | 37.76515 |
      | where.staff.lat   | 37.7652  |
    And the 6th ordered response status code is 200
    And the response payload properties for 7th ordered response are:
      | status           | with          |
      | where            | undefined     |
      | messages[3].text | I'm with you. |

  Scenario: Only the one on the way says where they are
    Given a PUT request to /_admin/apps/meet-other/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /meet-other/ecommerce/assist
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | reference | meet-other-1            |
      | sku       | boots                   |
      | store     | store-001               |
      | storeName | Hartwell Mission Street |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /meet-other/store-001/calls/meet-other-1/here
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | lat | 37.7652    |
      | lng | -122.41955 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 409
    And the response payload property error.message is "only the one on the way says where they are" for 3rd ordered response
