Feature: Web files
  A web app is files of its own, released beside the components and not in one of them. A
  composition names it on the component whose addresses it is for. A browser that opens one of
  those addresses is given the page, the same at each; the component answers everyone else, that
  page's own script included, with what is there.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |

  Scenario: A browser is given the page and everyone else what is at the address
    Given a PUT request to /_admin/apps/web-page/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                         |
      | scopes.main.components.desk.artifact          | shell@1.0.0                            |
      | scopes.main.components.desk.web               | leaflet@1.0.0                          |
      | scopes.main.components.placard.artifact       | placard@1.0.0                          |
      | scopes.main.components.placard.config.screens | [{"at":"ticket/:id","title":"Ticket"}] |
    And the request is executed
    And a 2nd ordered GET request to /web-page/main/desk/ticket/T-7
    And the request header accept is "text/html,application/xhtml+xml" for 2nd ordered request
    And a 3rd ordered GET request to /web-page/main/desk/ticket/T-7
    And the request header accept is "application/json" for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response headers for 2nd ordered response are:
      | content-type  | text/html; charset=utf-8 |
      | x-served-by   | leaflet@1.0.0            |
      | cache-control | no-cache                 |
    And the response body contains "<title>Leaflet</title>" for 2nd ordered response
    And the 3rd ordered response status code is 200
    And the response header x-served-by is "shell@1.0.0" for 3rd ordered response
    And the response payload property screen.title is "Ticket" for 3rd ordered response

  Scenario: The page finds its files and shows what the components say, at any address
    Given a PUT request to /_admin/apps/web-files/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                                       |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                          |
      | scopes.main.components.desk.web               | leaflet@1.0.0                                                                        |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                        |
      | scopes.main.components.placard.config.screens | [{"at":"ticket/:id/reply/:n","title":"A reply to a ticket"}]                         |
      | scopes.main.components.placard.config.panels  | [{"id":"said","screen":"ticket/reply","slot":"main","says":"The lift is out again"}] |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/web-files/main |
    When the "/desk/ticket/T-7/reply/2" page is opened
    Then the page shows "The lift is out again"

  Scenario: The page finds its files where the address ends with a slash
    Given a PUT request to /_admin/apps/web-slash/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                                       |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                          |
      | scopes.main.components.desk.web               | leaflet@1.0.0                                                                        |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                        |
      | scopes.main.components.placard.config.screens | [{"at":"ticket/:id/reply/:n","title":"A reply to a ticket"}]                         |
      | scopes.main.components.placard.config.panels  | [{"id":"said","screen":"ticket/reply","slot":"main","says":"The stairs are closed"}] |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/web-slash/main |
    When the "/desk/ticket/T-9/reply/4/" page is opened
    Then the page shows "The stairs are closed"

  Scenario: A component whose composition names no web files answers a browser with data
    Given a PUT request to /_admin/apps/web-none/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact | accounts@1.0.0 |
      | scopes.main.components.desk.artifact     | shell@1.0.0    |
    And the request is executed
    And a 2nd ordered GET request to /web-none/main/desk
    And the request header accept is "text/html" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the response header content-type is "application/json" for 2nd ordered response

  Scenario: New web files are released while the component behind them goes on running
    Given a PUT request to /_admin/apps/web-release/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact | accounts@1.0.0 |
      | scopes.main.components.desk.artifact     | shell@1.0.0    |
      | scopes.main.components.desk.web          | leaflet@1.0.0  |
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/web-release
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/web-release/scopes/main/components/desk
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact | shell@1.0.0   |
      | web      | leaflet@2.0.0 |
    And a 4th ordered GET request to /web-release/main/desk
    And the request header accept is "text/html" for 4th ordered request
    And a 5th ordered GET request to /_admin/apps/web-release/structure
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 3rd ordered response status code is 200
    And the response header x-served-by is "leaflet@2.0.0" for 4th ordered response
    And the response body contains "<title>Leaflet, second printing</title>" for 4th ordered response
    And the response payload properties for 5th ordered response are:
      | structure.components['main/desk'].web    | leaflet@2.0.0 |
      | structure.components['main/desk'].status | active        |

  Scenario: Web files are not a component and a component is not web files
    Given a PUT request to /_admin/apps/web-mixed/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.leaflet | leaflet@1.0.0 |
    And a 2nd ordered PUT request to /_admin/apps/web-mixed/composition
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | scopes.main.components.desk.artifact | shell@1.0.0   |
      | scopes.main.components.desk.web      | placard@1.0.0 |
    When the request is executed
    And the 2nd ordered request is executed
    Then the response status code is 400
    And the response payload property error.code is "NOT_A_COMPONENT"
    And the 2nd ordered response status code is 400
    And the response payload property error.code is "BAD_WEB" for 2nd ordered response

  Scenario: Files that could not be served are not published
    Given a PUT request to /_admin/artifacts/escaping/1.0.0
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | manifest | {"name":"escaping","version":"1.0.0","files":{"../up.js":{"type":"text/javascript","bytes":2},"index.html":{"type":"text/html","bytes":2}}} |
      | files    | aGloaQ==                                                                                                                                    |
    And a 2nd ordered PUT request to /_admin/artifacts/short/1.0.0
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | manifest | {"name":"short","version":"1.0.0","files":{"index.html":{"type":"text/html","bytes":400}}} |
      | files    | aGloaQ==                                                                                   |
    When the request is executed
    And the 2nd ordered request is executed
    Then the response status code is 400
    And the response payload property error.message is "escaping@1.0.0: \"../up.js\" is not a file's name here: letters, digits, dots, dashes and underscores, in folders if need be"
    And the 2nd ordered response status code is 400
    And the response payload property error.message is "short@1.0.0: the files are 400 bytes in all, and 4 were sent" for 2nd ordered response

  Scenario: Where the operator says which teams are trusted, web files are signed by one of them
    Given the appd command is run with 'trust web-unsigned --key acceptance/keys/operator.json --team fashion=acceptance/keys/fashion.json'
    And the appd command is run with 'publish framework/defaults/shell --key acceptance/keys/fashion.json'
    And a PUT request to /_admin/apps/web-unsigned/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact | shell@1.0.0   |
      | scopes.main.components.desk.web      | leaflet@1.0.0 |
    When the request is executed
    Then the response status code is 400
    And the response payload properties are:
      | error.code    | UNTRUSTED                                                                                       |
      | error.message | artifact leaflet@1.0.0 is not signed; "web-unsigned" runs only what a team it trusts has signed |
