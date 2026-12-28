Feature: How the shop looks is its design team's
  A price, a button and a line of the bag look as the design team's drawing has them. The other teams'
  components say what is on their part of a screen, and ask how that looks. So another look is a release of
  the drawing alone, and can be tried on some people first. No part of a screen is lost where the drawing has
  a fault: it is drawn plainly then, and can be read and pressed as before.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: The drawing breaks down, and a shopper buys all the same
    Given a PUT request to /_admin/apps/looks-broken/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request payload properties are:
      | scopes.ecommerce.components.drawing.limits.memory | 1 |
    And the request is executed
    And the shop web app with the following properties:
      | url | ${sys:host.url}/looks-broken/ecommerce |
    And the "/shop/product/mug" page is opened
    And the page shows "Matte Stoneware Mug"
    And the page shows "$12.00"
    When the "Add Matte Stoneware Mug to bag" button is clicked
    And the "Bag (1)" link is clicked
    Then the page shows "Your bag"
    And the page shows "Matte Stoneware Mug"
    And the "Check out" link is shown

  Scenario: The drawing is taken out, and an open page stays
    Given a PUT request to /_admin/apps/looks-gone/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered DELETE request to /_admin/apps/looks-gone/scopes/ecommerce/components/drawing
    And the shop web app with the following properties:
      | url | ${sys:host.url}/looks-gone/ecommerce |
    And the "/shop/product/mug" page is opened
    And the "Add Matte Stoneware Mug to bag" button is shown
    When the 2nd ordered request is executed
    And the "Add Matte Stoneware Mug to bag" button is clicked
    Then the page shows "1 in your bag"
    And the page shows "Matte Stoneware Mug"
    And the page shows "$12.00"

  Scenario: Another drawing is tried on a tenth of the shoppers, who find it on every page
    Given a PUT request to /_admin/apps/looks-tenth/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request payload properties are:
      | scopes.ecommerce.components.drawing.variants.next.artifact         | drawing@1.0.0 |
      | scopes.ecommerce.components.drawing.variants.next.config.corner    | 4             |
      | scopes.ecommerce.components.drawing.variants.next.audience.percent | 10            |
    And the request is executed
    And a 2nd ordered GET request to /looks-tenth/ecommerce/shop/product/mug
    And the request header accept is 'application/json' for 2nd ordered request
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And a 3rd ordered GET request to /looks-tenth/ecommerce/shop/product/tee
    And the request header accept is 'application/json' for 3rd ordered request
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    And a 4th ordered GET request to /looks-tenth/ecommerce/shop/product/mug
    And the request header accept is 'application/json' for 4th ordered request
    And the request header authorization is 'Bearer visitor-0000000000000000000000000000000000000000000000000000000000000001' for 4th ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | panels[4].from                                                      | ecommerce/cart-ui |
      | panels[4].blocks[0].blocks[0].column.children[0].style.borderRadius | 4                 |
    And the response payload properties for 3rd ordered response are:
      | panels[4].from                                                      | ecommerce/cart-ui |
      | panels[4].blocks[0].blocks[0].column.children[0].style.borderRadius | 4                 |
    And the response payload properties for 4th ordered response are:
      | panels[4].from                                                      | ecommerce/cart-ui |
      | panels[4].blocks[0].blocks[0].column.children[0].style.borderRadius | 26                |

  Scenario: Which component a discount comes from is said to whoever asks what the screen is made of
    Given a PUT request to /_admin/apps/looks-made/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request payload properties are:
      | scopes.ecommerce.components.sale.artifact          | promotion@1.0.0 |
      | scopes.ecommerce.components.sale.config.label      | Winter Sale     |
      | scopes.ecommerce.components.sale.config.percentOff | 20              |
      | scopes.ecommerce.components.sale.config.department | home            |
    And the request is executed
    And a 2nd ordered POST request to /looks-made/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | sku | mug |
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 2nd ordered request
    And the 2nd ordered request is executed
    And the shop web app with the following properties:
      | url                                                  | ${sys:host.url}/looks-made/ecommerce |
      | local storage.appd:looks-made/ecommerce/shop:session | key-ada-5d0c81f3                     |
    And the "/shop/bag" page is opened
    And the page shows "Winter Sale"
    And the page does not show "from ecommerce/sale"
    When the "Show what this is made of" button is clicked
    Then the page shows "from ecommerce/sale"
