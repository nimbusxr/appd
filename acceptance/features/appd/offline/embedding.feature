Feature: A component is embedded where its team says, unless the composition holds it back
  Every component runs at the origin. One whose team says so is embedded as well: it runs on
  nodes besides the origin, and goes on answering there when the origin cannot be reached. Its
  team says where: on any node, or only where something it names holds. A composition says
  nothing to have that, and a word to hold a component back; it cannot embed one whose team
  does not say it may be. Nothing names a place, or a kind of device: what a condition is
  about is the application's to know. A component whose configuration names a secret stays at
  the origin whatever anyone says, because a secret is given to a component there and nowhere
  else. (One that has a system outside asked with a key goes to a machine that was enrolled to ask
  the same, and has a key of its own there: connections/keys.feature.)

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the provider service with the following properties:
      | url | ${sys:provider.url} |

  Scenario: A composition cannot embed a component whose team does not say it may be
    Given a PUT request to /_admin/apps/embed-team/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/embed-team/scopes/ecommerce/components/payments
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact | payments@1.0.0 |
      | embed    | true           |
    And a 3rd ordered GET request to /_admin/apps/embed-team
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 400
    And the response payload properties for 2nd ordered response are:
      | error.code    | UNEMBEDDABLE                                                                                                              |
      | error.message | "payments" is to be embedded, and payments@1.0.0 does not say it may be: its team says that, with "embed" in its manifest |
    And the response payload property generation is 1 for 3rd ordered response

  Scenario: A composition holds a component back with a word appd knows, and no kind of device has one
    Given a PUT request to /_admin/apps/embed-word/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/embed-word/scopes/ecommerce/components/catalog
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact | catalog@1.0.0 |
      | embed    | kiosk         |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 400
    And the response payload property error.code is "BAD_EMBED" for 2nd ordered response

  Scenario: A component whose configuration names a secret is not embedded for the asking
    Given a PUT request to /_admin/apps/embed-secret/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/embed-secret/scopes/ecommerce/components/pricing
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact                 | pricing@1.0.0         |
      | embed                    | true                  |
      | config.rates.key.$secret | pricing/rates-service |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 400
    And the response payload properties for 2nd ordered response are:
      | error.code    | SECRET_OFF_ORIGIN                                                                                                         |
      | error.message | "pricing" is to be embedded, and its configuration names a secret: a secret is resolved at the origin and never leaves it |

  Scenario: A secret is used at the origin, and shown to nobody who looks at the composition
    Given a PUT request to /_admin/secrets/embed-given/provider-key
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | value | sk_test_place_given_9f27 |
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/embed-given/scopes/shop/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact                            | payments@1.0.0                    |
      | config.outside.provider.url         | http://provider.localhost:8789/v1 |
      | config.outside.provider.key.$secret | embed-given/provider-key          |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /embed-given/shop/payments
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | orderId | embed-given-1 |
      | amount  | 1200          |
    And a 4th ordered GET request to /_admin/apps/embed-given/scopes/shop/components/payments
    And a GET request to /books/sk_test_place_given_9f27 on provider
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the request is executed on provider
    Then the 3rd ordered response status code is 201
    And the response payload properties for response on provider are:
      | charged | 1200 |
    And the response payload properties for 4th ordered response are:
      | config.outside.provider.key.$secret | embed-given/provider-key |

  Scenario: A node nobody enrolled is sent the components embedded on any node and no others
    Given a PUT request to /_admin/apps/embed-sent/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/embed-sent on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | embed-sent      |
    When the request is executed on edge
    Then the response status code is 200 on edge
    And the response payload properties for response on edge are:
      | enrolled       | false                                     |
      | link           | up                                        |
      | generation     | 1                                         |
      | components[0]  | ecommerce/cart cart@1.0.0                 |
      | components[2]  | ecommerce/catalog catalog@1.0.0           |
      | components[8]  | ecommerce/inventory-ui inventory-ui@1.0.0 |
      | components[10] | ecommerce/orders orders@1.0.0             |
      | components[11] | ecommerce/orders-ui orders-ui@1.0.0       |
      | components[12] | ecommerce/pricing pricing@1.0.0           |
      | components[13] | ecommerce/shop shell@1.0.0                |
      | components[14] | store-001/returns-shop returns-shop@1.0.0 |
      | components[15] | store-001/store-guide store-guide@1.0.0   |
      | components[17] | undefined                                 |
