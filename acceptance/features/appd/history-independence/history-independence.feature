Feature: History-independent composition
  What an application is depends on the composition it was asked to be, not on the route it
  took there. Structure means running components, capabilities, routes, entity kinds,
  registrations and who depends on whom. Business data is not structure.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A composition reached through replacements and removals equals one applied directly
    Given a PUT request to /_admin/apps/history-direct/composition
    And a request payload using an application/json final.json resource
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/history-detour/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/omnichannel.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/history-detour/scopes/ecommerce/components/payments
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact | payments@2.0.0 |
    And the 3rd ordered request is executed
    And a 4th ordered DELETE request to /_admin/apps/history-detour/scopes/ecommerce/components/shipping
    And the 4th ordered request is executed
    And a 5th ordered POST request to /history-detour/ecommerce/carts/kept/items
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | sku | mug |
    And the 5th ordered request is executed
    And a 6th ordered PUT request to /_admin/apps/history-detour/composition
    And a request payload using an application/json final.json resource for 6th ordered request
    And the 6th ordered request is executed
    And a 7th ordered GET request to /_admin/equivalence?left=history-direct&right=history-detour
    When the 7th ordered request is executed
    Then the response payload properties for 7th ordered response are:
      | equivalent                  | true |
      | differences                 | []   |
      | left.settled                | true |
      | right.settled               | true |
      | left.summary.active         | 10   |
      | right.summary.active        | 10   |
      | right.summary.routes        | 22   |
      | right.summary.registrations | 3    |

  Scenario: A composition that is already in place is applied again and nothing new is published
    Given a PUT request to /_admin/apps/history-again/composition
    And a request payload using an application/json final.json resource
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/history-again/composition
    And a request payload using an application/json final.json resource for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload property generation is 1 for 2nd ordered response

  Scenario: Installing dependents before their providers ends in the same composition
    Given a PUT request to /_admin/apps/history-forward/composition
    And a request payload using an application/json final.json resource
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/history-backward/composition
    And a request payload using an application/json dependents-only.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/history-backward/composition
    And a request payload using an application/json final.json resource for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /_admin/equivalence?left=history-forward&right=history-backward
    When the 4th ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | components['ecommerce/shipping']  | pending |
      | components['ecommerce/clearance'] | pending |
    And the response payload properties for 4th ordered response are:
      | equivalent  | true |
      | differences | []   |

  Scenario: Compositions that differ are told apart
    Given a PUT request to /_admin/apps/history-same/composition
    And a request payload using an application/json final.json resource
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/history-other/composition
    And a request payload using an application/json final.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/history-other/scopes/ecommerce/components/payments
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact | payments@2.0.0 |
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /_admin/equivalence?left=history-same&right=history-other
    When the 4th ordered request is executed
    Then the response payload properties for 4th ordered response are:
      | equivalent     | false                                |
      | differences[0] | capabilities: ecommerce/cap:payments |
