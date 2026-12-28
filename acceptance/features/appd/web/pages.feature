Feature: What a browser does with what it is given
  Components answer with data, and a web app shows it. A browser that is sent to the address of a component
  shows what is there and runs none of it: what the browser keeps for whoever is signed in is for the pages
  of the application only. And whose request it is only such a page can say. What a browser sends by itself,
  whichever page made it ask, says nothing of that.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |

  @asvs:3.2.1
  Scenario: The script in a page that a component answers with is not run
    Given a PUT request to /_admin/apps/page-script/composition
    And a request payload using an application/json empty content template
    And the request payload property scopes.main.components.greedy.artifact is "greedy@1.0.0"
    And the request is executed
    And the desk web app with the following properties:
      | url                                              | ${sys:host.url}/page-script/main |
      | local storage.appd:page-script/main/desk:session | key-ada-5d0c81f3                 |
    When the "/greedy/page" page is opened
    Then the page shows "A receipt"
    And the page does not show "Took"

  @asvs:3.2.1
  Scenario: Nor is it run where a node hands the page out
    Given a PUT request to /_admin/apps/page-node/composition
    And a request payload using an application/json empty content template
    And the request payload property scopes.main.components.greedy.artifact is "greedy@1.0.0"
    And the request is executed
    And a PUT request to /_edge/nodes/page-node on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | page-node       |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/page-node/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/page-node/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And the desk web app with the following properties:
      | url                                            | ${sys:edge.url}/@page-node/page-node/main |
      | local storage.appd:page-node/main/desk:session | key-ada-5d0c81f3                          |
    When the "/greedy/page" page is opened
    Then the page shows "A receipt"
    And the page does not show "Took"

  @asvs:3.4.4
  @asvs:3.4.6
  Scenario: With every answer a browser is told what it may do with it
    Given a PUT request to /_admin/apps/page-told/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact | accounts@1.0.0 |
      | scopes.main.components.desk.artifact     | shell@1.0.0    |
      | scopes.main.components.desk.web          | leaflet@1.0.0  |
      | scopes.main.components.greedy.artifact   | greedy@1.0.0   |
    And a 2nd ordered GET request to /page-told/main/greedy
    And a 3rd ordered GET request to /page-told/main/nothing-is-here
    And a 4th ordered POST request to /page-told/main/greedy/count
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | million | 1 |
    And a 5th ordered GET request to /page-told/main/desk
    And the request header accept is "text/html" for 5th ordered request
    And a 6th ordered GET request to /page-told/_oauth/authorize
    When the request is executed
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    Then the response headers match:
      | x-content-type-options  | ^nosniff$                          |
      | content-security-policy | ^sandbox; .*frame-ancestors 'self' |
    And the 2nd ordered response status code is 200
    And the response headers for 2nd ordered response match:
      | x-content-type-options  | ^nosniff$                          |
      | content-security-policy | ^sandbox; .*frame-ancestors 'self' |
    And the 3rd ordered response status code is 404
    And the response headers for 3rd ordered response match:
      | x-content-type-options  | ^nosniff$                          |
      | content-security-policy | ^sandbox; .*frame-ancestors 'self' |
    And the 4th ordered response status code is 200
    And the response headers for 4th ordered response match:
      | x-content-type-options  | ^nosniff$                          |
      | content-security-policy | ^sandbox; .*frame-ancestors 'self' |
    And the 5th ordered response status code is 200
    And the response headers for 5th ordered response are:
      | x-content-type-options  | nosniff                                                    |
      | content-security-policy | object-src 'none'; base-uri 'self'; frame-ancestors 'self' |
      | referrer-policy         | same-origin                                                |
    And the response header content-type matches ^text/html.* for 6th ordered response
    And the response headers for 6th ordered response match:
      | x-content-type-options  | ^nosniff$                |
      | content-security-policy | .*frame-ancestors 'none' |

  @asvs:14.3.2
  Scenario: A browser is told to keep nothing of what somebody is shown, and may keep the files of a web app
    Given a PUT request to /_admin/apps/page-kept/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact        | greeter@1.0.0           |
      | scopes.main.components.desk.artifact           | shell@1.0.0             |
      | scopes.main.components.desk.web                | leaflet@1.0.0           |
      | scopes.main.components.guestbook.artifact      | roaming-guestbook@1.0.0 |
      | scopes.main.components.guestbook.config.people | true                    |
    And the request is executed
    And a 2nd ordered GET request to /page-kept/main/desk
    And the request header accept is "application/json" for 2nd ordered request
    And the request header authorization is 'Bearer emma' for 2nd ordered request
    And a 3rd ordered GET request to /page-kept/main/desk
    And the request header accept is "text/html" for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload property panels[4].blocks[0].text is "emma is here" for 2nd ordered response
    And the response header cache-control is 'no-store' for 2nd ordered response
    And the response header cache-control is 'no-cache' for 3rd ordered response

  @asvs:3.5.1
  Scenario: A session that a browser sends by itself is nobody's
    Given a PUT request to /_admin/apps/page-cookie/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /page-cookie/ecommerce/carts/acct_7f3a9c2e41b8d605/items
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property sku is "mug" for 2nd ordered request
    And the request header cookie is "session=key-ada-5d0c81f3" for 2nd ordered request
    And a 3rd ordered GET request to /page-cookie/ecommerce/carts/acct_7f3a9c2e41b8d605
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 401
    And the 3rd ordered response status code is 200
    And the response payload property lines[0] is undefined for 3rd ordered response
