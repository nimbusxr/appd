Feature: The person's own page and app hand the shop's tools to their assistant
  The browser's assistant (WebMCP) and Siri or Gemini (two actions built into the app once: list
  the tools, use a tool) work inside the person's own page or app, with its session. Using a tool
  there is one request to appd, which checks the input as it does an outside assistant's and asks
  the tool's route as the person.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: The page and the app list the shop's tools
    Given a PUT request to /_admin/apps/own-list/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered GET request to /own-list/ecommerce/tools/shop
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | brand         | Hartwell            |
      | tools[0].name | call_for_assistance |
      | tools[0].acts | true                |
      | tools[0].team | Service             |
      | tools[1].name | find_product        |
      | tools[1].acts | false               |
      | tools[2].name | store_stock         |
      | tools[3]      | undefined           |

  Scenario: The person's assistant uses a tool with the person's own session
    Given a PUT request to /_admin/apps/own-use/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /own-use/ecommerce/_tools/shop/call_for_assistance
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | store     | store-001               |
      | storeName | Hartwell Mission Street |
      | sku       | boots                   |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | status        | open               |
      | customer.name | Ada Lovelace       |
      | product.name  | Fell Walking Boots |

  Scenario: Input a tool does not take is refused before anything runs
    Given a PUT request to /_admin/apps/own-input/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /own-input/ecommerce/_tools/shop/store_stock
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku | boots |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 422
    And the response payload properties for 2nd ordered response are:
      | error.code    | BAD_INPUT         |
      | error.message | store is required |

  @asvs:8.2.1
  Scenario: What is put into a tool leads nowhere but to that tool
    Given a PUT request to /_admin/apps/own-beside/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact    | accounts@1.0.0                                                                                                                                             |
      | scopes.main.components.desk.artifact        | shell@1.0.0                                                                                                                                                |
      | scopes.main.components.placard.artifact     | placard@1.0.0                                                                                                                                              |
      | scopes.main.components.placard.config.tools | [{"name":"placard","does":"What a placard says","path":"/placards/{id}"},{"name":"noted","does":"What was noted about one","path":"/placards/{id}/notes"}] |
    And the request is executed
    And a 2nd ordered POST request to /own-beside/main/_tools/desk/placard
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | id | "7" |
    And a 3rd ordered POST request to /own-beside/main/_tools/desk/placard
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | id | all |
    And a 4th ordered POST request to /own-beside/main/_tools/desk/noted
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | id | "." |
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload property placard is '"7"' for 2nd ordered response
    And the 3rd ordered response status code is 403
    And the response payload property placards is undefined for 3rd ordered response
    And the 4th ordered response status code is 422
    And the response payload property placard is undefined for 4th ordered response
