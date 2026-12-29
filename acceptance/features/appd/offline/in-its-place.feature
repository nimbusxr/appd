Feature: What answers in the origin's place is not the origin
  On the way from a device to the origin there is whatever a network has: a page to sign in at, a
  firewall, a balancer, a page that says when everything is back. It answers too, and often with a
  status that says that all is well. A device takes nothing for an answer that appd did not give:
  people go on working on it, and what they did waits there for as long as it takes.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    # What stands on the way: it passes on what it is sent for an application whose name begins with "way-"
    # (models/mappings/way.json), but for what a scenario has it answer itself.
    And the way service with the following properties:
      | url | ${sys:models.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  Scenario: What was done with no connection arrives once the page that stood in the origin's place has gone
    Given a PUT request to /_admin/apps/way-arrives/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /way-arrives/main/cloakroom/hook/one/hat
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property note is "Maya's" for 2nd ordered request
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/way-arrives on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:models.url} |
      | app    | way-arrives       |
    And the request is executed on edge
    And a 2nd ordered GET request to /@way-arrives/way-arrives/main/cloakroom/hook/one on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/way-arrives/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/way-arrives/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered PUT request to /@way-arrives/way-arrives/main/cloakroom/hook/one/coat on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload property note is "Ada's" for 5th ordered request on edge
    And the 5th ordered request is executed on edge
    And the 5th ordered response status code is 201 on edge
    And a POST request to /__admin/mappings on way
    And a request payload using an application/json empty content template for request on way
    And the request payload properties for request on way are:
      | id                     | 2f0c7a51-6b1e-4c1d-9a44-7e0b5d3c8a01 |
      | priority               | 1                                    |
      | request.method         | ANY                                  |
      | request.urlPathPattern | /way-arrives/.*                      |
      | response.status        | 200                                  |
      | response.body          | <h1>We will be right back</h1>       |
    And the request is executed on way
    And a 6th ordered POST request to /_edge/nodes/way-arrives/link on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload properties for 6th ordered request on edge are:
      | up | true |
    And the 6th ordered request is executed on edge
    And a 2nd ordered DELETE request to /__admin/mappings/2f0c7a51-6b1e-4c1d-9a44-7e0b5d3c8a01 on way
    When the 2nd ordered request is executed on way
    And the helper command is run with "until /way-arrives/main/cloakroom/hook/one has.coat=Ada's --within 30"
    Then the helper command's output has the following properties:
      | has.hat  | Maya's |
      | has.coat | Ada's  |

  Scenario Outline: While <what> answers in the origin's place, a device says so and keeps what was done
    Given a PUT request to /_admin/apps/<app>/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact | roaming-board@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/<app> on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:models.url} |
      | app    | <app>             |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/<app>/link on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | up | false |
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /@<app>/<app>/main/board/suggestions on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload property says is "Longer hours" for 3rd ordered request on edge
    And the 3rd ordered request is executed on edge
    And the 3rd ordered response status code is 202 on edge
    And a POST request to /__admin/mappings on way
    And a request payload using an application/json empty content template for request on way
    And the request payload properties for request on way are:
      | priority                  | 1                              |
      | request.method            | ANY                            |
      | request.urlPathPattern    | /<app>/.*                      |
      | response.status           | <status>                       |
      | response.headers.location | https://network.example/       |
      | response.body             | <h1>We will be right back</h1> |
    And the request is executed on way
    And a 4th ordered POST request to /_edge/nodes/<app>/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | true |
    When the 4th ordered request is executed on edge
    Then the response payload properties for 4th ordered response on edge are:
      | link           | down                                                              |
      | instead        | <status>                                                          |
      | problem        | something else answers where the origin should be (HTTP <status>) |
      | outbox.pending | 1                                                                 |
      | outbox.applied | 0                                                                 |
      | outbox.refused | 0                                                                 |

    Examples:
      | what                                     | app          | status |
      | a page that says when everything is back | way-soon     | 200    |
      | a page to sign in at                     | way-sign-in  | 302    |
      | a firewall                               | way-firewall | 403    |
      | a balancer with nobody behind it         | way-nobody   | 503    |

  Scenario: A firewall that does not let one request through keeps none of the others back
    What was done is told in one request. The firewall lets that through no more than the one it minds, so each is told by itself.
    Given a PUT request to /_admin/apps/way-one/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /way-one/main/cloakroom/hook/one/hat
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property note is "Rosa's" for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /way-one/main/cloakroom/hook/two/hat
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload property note is "Kim's" for 3rd ordered request
    And the 3rd ordered request is executed
    And a PUT request to /_edge/nodes/way-one on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:models.url} |
      | app    | way-one           |
    And the request is executed on edge
    And a 2nd ordered GET request to /@way-one/way-one/main/cloakroom/hook/one on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@way-one/way-one/main/cloakroom/hook/two on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/way-one/sync on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/way-one/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | false |
    And the 5th ordered request is executed on edge
    And a 6th ordered PUT request to /@way-one/way-one/main/cloakroom/hook/one/coat on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload property note is "Ada's" for 6th ordered request on edge
    And the 6th ordered request is executed on edge
    And a 7th ordered PUT request to /@way-one/way-one/main/cloakroom/hook/two/coat on edge
    And a request payload using an application/json empty content template for 7th ordered request on edge
    And the request payload property note is "Maya's" for 7th ordered request on edge
    And the 7th ordered request is executed on edge
    And a POST request to /__admin/mappings on way
    And a request payload using an application/json empty content template for request on way
    And the request payload properties for request on way are:
      | priority               | 1                                                 |
      | request.method         | ANY                                               |
      | request.urlPathPattern | /way-one/(_edge/told\|main/cloakroom/hook/one/.*) |
      | response.status        | 403                                               |
      | response.body          | <h1>Blocked</h1>                                  |
    And the request is executed on way
    And a 8th ordered POST request to /_edge/nodes/way-one/link on edge
    And a request payload using an application/json empty content template for 8th ordered request on edge
    And the request payload properties for 8th ordered request on edge are:
      | up | true |
    And a 4th ordered GET request to /way-one/main/cloakroom/hook/two
    When the 8th ordered request is executed on edge
    And the 4th ordered request is executed
    Then the response payload properties for 8th ordered response on edge are:
      | outbox.pending | 1                                                            |
      | outbox.applied | 1                                                            |
      | problem        | something else answers where the origin should be (HTTP 403) |
    And the response payload property has.coat is "Maya's" for 4th ordered response

  Scenario: A page goes on in a browser while another answers in its place, and what was done on it arrives
    Given a PUT request to /_admin/apps/way-browser/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered PUT request to /way-browser/ecommerce/inventory/online/mug
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | onHand | 10 |
    And the 2nd ordered request is executed
    And the shop web app with the following properties:
      | url                                                   | ${sys:models.url}/way-browser/ecommerce |
      | local storage.appd:way-browser/ecommerce/shop:session | key-ada-5d0c81f3                        |
    And the "/shop/product/mug" page is opened
    And within 30s the page shows "Works without a connection."
    And a POST request to /__admin/mappings on way
    And a request payload using an application/json empty content template for request on way
    And the request payload properties for request on way are:
      | id                     | 9b1d4e36-0c7f-4f52-8e2a-5a6c3d1f7b02 |
      | priority               | 1                                    |
      | request.method         | ANY                                  |
      | request.urlPathPattern | /way-browser/.*                      |
      | response.status        | 200                                  |
      | response.body          | <h1>We will be right back</h1>       |
    And the request is executed on way
    And the page is reloaded
    And the "Add Matte Stoneware Mug to bag" button is clicked
    And within 15s the page shows "Offline. 1 change will be sent when you are back."
    And a 2nd ordered DELETE request to /__admin/mappings/9b1d4e36-0c7f-4f52-8e2a-5a6c3d1f7b02 on way
    And a 3rd ordered GET request to /way-browser/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    When the 2nd ordered request is executed on way
    And within 30s the page shows "Works without a connection."
    And the 3rd ordered request is executed
    Then the response payload properties for 3rd ordered response are:
      | lines[0].sku      | mug |
      | lines[0].quantity | 1   |
