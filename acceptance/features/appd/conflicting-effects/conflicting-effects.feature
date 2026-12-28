Feature: Conflicting effects
  A capability, a route and an entity kind each have one owner per scope. The policy for a
  second claimant is to reject the change that brings it, whole, and say who holds the claim.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A component claiming a route another component holds is rejected
    Given a PUT request to /_admin/apps/conflict-route/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/conflict-route/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact | squatter@1.0.0 |
    And a 3rd ordered GET request to /conflict-route/ecommerce/products
    And a 4th ordered GET request to /_admin/apps/conflict-route/scopes/ecommerce/components/squatter
    And a 5th ordered GET request to /conflict-route/ecommerce/squatter
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 2nd ordered response status code is 409
    And the response payload properties for 2nd ordered response are:
      | error.code    | CONFLICT                                                                                     |
      | error.message | ecommerce/squatter and ecommerce/catalog both claim route GET /products in scope "ecommerce" |
    And the response header x-served-by is 'catalog@1.0.0' for 3rd ordered response
    And the response payload property products[0].sku is 'tee' for 3rd ordered response
    And the 4th ordered response status code is 404
    And the 5th ordered response status code is 404

  Scenario: A component claiming a capability another component provides is rejected
    Given a PUT request to /_admin/apps/conflict-capability/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/conflict-capability/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact | rival-pricing@1.0.0 |
    And a 3rd ordered GET request to /_admin/apps/conflict-capability/scopes/ecommerce/components/cart
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 409
    And the response payload properties for 2nd ordered response are:
      | error.code    | CONFLICT                                                                                           |
      | error.message | ecommerce/rival-pricing and ecommerce/pricing both claim capability "pricing" in scope "ecommerce" |
    And the response payload properties for 3rd ordered response are:
      | status            | active            |
      | dependsOn.pricing | ecommerce/pricing |

  Scenario: Removing a component does not remove a same-named route owned by another scope's component
    Given a PUT request to /_admin/apps/conflict-scopes/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/conflict-scopes/scopes/pop-up/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact | squatter@1.0.0 |
    And the 2nd ordered request is executed
    And a 3rd ordered GET request to /conflict-scopes/pop-up/products
    And the 3rd ordered request is executed
    And a 4th ordered DELETE request to /_admin/apps/conflict-scopes/scopes/pop-up/components/squatter
    And a 5th ordered GET request to /conflict-scopes/pop-up/products
    And a 6th ordered GET request to /conflict-scopes/ecommerce/products
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response header x-served-by is 'squatter@1.0.0' for 3rd ordered response
    And the 4th ordered response status code is 200
    And the 5th ordered response status code is 404
    And the 6th ordered response status code is 200
    And the response header x-served-by is 'catalog@1.0.0' for 6th ordered response
