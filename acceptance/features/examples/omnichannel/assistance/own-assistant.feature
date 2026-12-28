Feature: The shop's own assistant uses the shop's tools, as the person who asked
  Hartwell's assistant is one more component, the AI team's. It has no way into the shop of its
  own: its composition hands it the tools the other teams registered with the shop's shell, the
  ones appd offers any assistant over MCP. It uses those that only look, as the person who asked,
  and appd checks what it puts in. A tool that changes something is never used for the person:
  they are offered a button, and pressing it is theirs. The model it asks is the stand-in.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the mocked models service with the following properties:
      | url | ${sys:models.url} |

  Scenario: The assistant looks things up with the teams' tools and says what it found
    Given a PUT request to /_admin/apps/own-looks/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /own-looks/store-001/inventory/boots/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 3 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /own-looks/ecommerce/assistant
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | text | Do you have walking boots at Mission Street? |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 200
    And the response payload properties for 3rd ordered response are:
      | did[0].tool | find_product                                                        |
      | did[0].team | Catalog                                                             |
      | did[1].tool | store_stock                                                         |
      | did[1].team | Inventory                                                           |
      | did[1].ok   | true                                                                |
      | did[2]      | undefined                                                           |
      | said        | Yes, Hartwell Mission Street has 3 pairs of the Fell Walking Boots. |
      | offer       | null                                                                |
    And the mocked models model was offered the find_product tool in the request about 'Do you have walking boots at Mission Street'
    And the mocked models model was offered the store_stock tool in the request about 'Do you have walking boots at Mission Street'
    And the mocked models model was offered the call_for_assistance tool in the request about 'Do you have walking boots at Mission Street'
    And the mocked models model's request about 'Do you have walking boots at Mission Street' contains 'Fell Walking Boots'
    And the mocked models model's request about 'Do you have walking boots at Mission Street' contains 'onHand'

  Scenario: A tool that changes something is not used: the person is offered a button
    Given a PUT request to /_admin/apps/own-offers/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /own-offers/ecommerce/assistant
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | text | Can someone at Mission Street help me with the walking boots? |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And a 3rd ordered GET request to /own-offers/store-001/handheld?panel=calls
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | said              | I can ask someone at Hartwell Mission Street to come and help you with the Fell Walking Boots. |
      | did[0]            | undefined                                                                                      |
      | offer.tool        | call_for_assistance                                                                            |
      | offer.team        | Service                                                                                        |
      | offer.taken       | false                                                                                          |
      | offer.input.store | store-001                                                                                      |
      | offer.input.sku   | boots                                                                                          |
    And the 3rd ordered response status code is 404
    And the response payload properties for 3rd ordered response are:
      | error.message | this screen has no panel "calls" |

  Scenario: The person presses the button, and it is done as them
    Given a PUT request to /_admin/apps/own-press/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the shop web app with the following properties:
      | url                                                 | ${sys:host.url}/own-press/ecommerce |
      | device                                              | iPhone 15                           |
      | location                                            | 37.76515, -122.41962                |
      | permissions                                         | geolocation                         |
      | local storage.appd:own-press/ecommerce/shop:session | key-ada-5d0c81f3                    |
    And the "/shop/product/boots" page is opened
    And the "Ask Hartwell" field is filled with "Could someone bring the walking boots to me?"
    And the "Ask" button is clicked
    And the page shows "I can ask someone at Hartwell Mission Street to bring you the Fell Walking Boots."
    And the page shows "Nothing is done until you press this. It is the Service team's tool."
    When the "Yes, call for assistance" button is clicked
    Then the page shows "Done: call for assistance."
    And the page shows "You called for assistance. The staff have been told."
    And the page does not show "Yes, call for assistance"

  Scenario: Pressed twice, what was offered is done once
    Given a PUT request to /_admin/apps/own-once/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /own-once/ecommerce/_tools/shop/call_for_assistance?tell=/assistant/offers/own-once-offer
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | store     | store-001               |
      | storeName | Hartwell Mission Street |
      | sku       | boots                   |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /own-once/ecommerce/_tools/shop/call_for_assistance?tell=/assistant/offers/own-once-offer
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | store     | store-001               |
      | storeName | Hartwell Mission Street |
      | sku       | boots                   |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 200
    And the response header idempotency-replayed is '"true"' for 3rd ordered response
    And the response payload properties for 3rd ordered response are:
      | status        | open         |
      | customer.name | Ada Lovelace |

  Scenario: What is told of a pressed button is a route of the shop, or nothing is done
    Given a PUT request to /_admin/apps/own-tell/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /own-tell/ecommerce/_tools/shop/call_for_assistance?tell=/_admin/apps
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | store     | store-001               |
      | storeName | Hartwell Mission Street |
      | sku       | boots                   |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And a 3rd ordered GET request to /own-tell/store-001/handheld?panel=calls
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 400
    And the response payload properties for 2nd ordered response are:
      | error.code    | BAD_TELL                                                |
      | error.message | what is told of a pressed tool is a route of this scope |
    And the 3rd ordered response status code is 404

  Scenario: Each person's conversation with the assistant is their own
    Given a PUT request to /_admin/apps/own-private/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /own-private/ecommerce/assistant
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | text | Do you sell walking boots? |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered GET request to /own-private/ecommerce/shop/product/boots?panel=ask
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And a 4th ordered GET request to /own-private/ecommerce/shop/product/boots?panel=ask
    And the request header authorization is 'Bearer key-bob-92ae4b17' for 4th ordered request
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the response payload properties for 3rd ordered response are:
      | team           | AI                                    |
      | blocks[3].text | You asked: Do you sell walking boots? |
      | blocks[4].text | Yes: the Fell Walking Boots.          |
    And the response payload properties for 4th ordered response are:
      | team                  | AI           |
      | blocks[1].field.label | Ask Hartwell |
      | blocks[3]             | undefined    |

  Scenario: A component that is not handed a shell's tools is refused them
    Given a PUT request to /_admin/apps/own-unhanded/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/own-unhanded/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact | borrower@1.0.0 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /own-unhanded/ecommerce/borrow
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | name        | store_stock |
      | input.store | store-001   |
      | input.sku   | boots       |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 403
    And the response payload properties for 3rd ordered response are:
      | error.message | ecommerce/borrower is not handed the tools of "shop.ui": its composition says which it is, in "tools" |

  Scenario: A component that is handed a shell's tools uses one that looks, as the person
    Given a PUT request to /_admin/apps/own-handed/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/own-handed/scopes/ecommerce/components
    And a request payload using an application/json payloads/borrower-handed.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /own-handed/store-001/inventory/boots/receive
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | quantity | 4 |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /own-handed/ecommerce/borrow
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | name        | store_stock |
      | input.store | store-001   |
      | input.sku   | boots       |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 4th ordered request
    When the 4th ordered request is executed
    Then the 4th ordered response status code is 200
    And the response payload properties for 4th ordered response are:
      | found.onHand | 4 |

  Scenario: appd refuses a component a tool that changes something
    Given a PUT request to /_admin/apps/own-acting/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/own-acting/scopes/ecommerce/components
    And a request payload using an application/json payloads/borrower-handed.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /own-acting/ecommerce/borrow
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | name            | call_for_assistance     |
      | input.store     | store-001               |
      | input.storeName | Hartwell Mission Street |
      | input.sku       | boots                   |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And a 4th ordered GET request to /own-acting/store-001/handheld?panel=calls
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 3rd ordered response status code is 403
    And the response payload properties for 3rd ordered response are:
      | error.message | call_for_assistance changes something: that is the person's own to do, by pressing it, and no component does it for them |
    And the 4th ordered response status code is 404

  Scenario: What a component puts into a tool is checked before anything runs
    Given a PUT request to /_admin/apps/own-checked/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/own-checked/scopes/ecommerce/components
    And a request payload using an application/json payloads/borrower-handed.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /own-checked/ecommerce/borrow
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | name      | store_stock |
      | input.sku | boots       |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 422
    And the response payload properties for 3rd ordered response are:
      | error.message | store is required |

  Scenario: A tool is used as someone, so nobody signed in uses none
    Given a PUT request to /_admin/apps/own-nobody/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/own-nobody/scopes/ecommerce/components
    And a request payload using an application/json payloads/borrower-handed.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /own-nobody/ecommerce/borrow
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | name        | store_stock |
      | input.store | store-001   |
      | input.sku   | boots       |
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 401
    And the response payload properties for 3rd ordered response are:
      | error.message | a tool is used as someone: sign in first |
