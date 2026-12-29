Feature: Independent component loading
  The component is the unit of deployment. A component the host has never seen is built,
  published and installed while the application runs. The host is not rebuilt or restarted.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |

  @compilers
  Scenario: A component built after the application started becomes reachable
    Given a PUT request to /_admin/apps/loading/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /loading/ecommerce/carts/first/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku      | tee |
      | quantity | 2   |
    And the 2nd ordered request is executed
    And the appd command is run with 'publish examples/omnichannel/extensions/loyalty'
    And a 3rd ordered POST request to /_admin/apps/loading/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact | loyalty@1.0.0 |
    And a 4th ordered GET request to /loading/ecommerce/loyalty/offers
    And a 5th ordered GET request to /loading/ecommerce/carts/first
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the appd command's exit code is 0
    And the appd command's output has the following properties:
      | published[0].artifact | loyalty@1.0.0 |
    And the response payload properties for 2nd ordered response are:
      | totals.total | 5000 |
    And the 3rd ordered response status code is 201
    And the response payload property components['ecommerce/loyalty'] is 'active' for 3rd ordered response
    And the 4th ordered response status code is 200
    And the response header x-served-by is 'loyalty@1.0.0' for 4th ordered response
    And the response payload property offers[0].label is 'Member discount' for 4th ordered response
    And the response payload properties for 5th ordered response are:
      | totals.subtotal           | 5000              |
      | totals.discounts[0].label | Member discount   |
      | totals.discounts[0].by    | ecommerce/loyalty |
      | totals.total              | 4500              |

  Scenario: A component's route does not exist before the component is installed
    Given a PUT request to /_admin/apps/loading-before/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered GET request to /loading-before/ecommerce/loyalty/offers
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 404
    And the response payload property error.code is 'NO_ROUTE' for 2nd ordered response

  Scenario: A component that is installed under another name than its own is given another version by the name it has there
    Given a PUT request to /_admin/apps/loading-renamed/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.wardrobe.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/loading-renamed/structure
    When the appd command is run with 'replace loading-renamed main wardrobe 2.1.0'
    And the 2nd ordered request is executed
    Then the appd command's exit code is 0
    And the response payload properties for 2nd ordered response are:
      | structure.components['main/wardrobe'].artifact | cloakroom@2.1.0 |

  Scenario: An artifact that contains script instead of WebAssembly is refused
    Given a PUT request to /_admin/artifacts/sneaky/1.0.0
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | manifest.name    | sneaky               |
      | manifest.version | 1.0.0                |
      | wasm             | ZXhwb3J0IGRlZmF1bHQ= |
    When the request is executed
    Then the response status code is 400
    And the response payload properties are:
      | error.code    | BAD_COMPONENT                          |
      | error.message | sneaky@1.0.0: not a WebAssembly module |
