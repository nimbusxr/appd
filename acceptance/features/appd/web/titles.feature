Feature: What a page says of itself before any script runs
  A web app draws a screen once it runs. Whoever looks at a page without running it, a search engine or a
  messenger that shows what is behind a link, sees only what is in the page as it is sent. So the page of
  a screen has its title in it, and whatever else the component says of it whose screen it is. That is
  asked for nobody in particular, and no page waits long for it.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |

  Scenario: The page of a screen has its title, its description and its picture in it
    Given a PUT request to /_admin/apps/titles-said/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                                                                                                                                                                                |
      | scopes.main.components.desk.web               | leaflet@1.0.0                                                                                                                                                                                                                                                                              |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                                                                                                                                                                                                                              |
      | scopes.main.components.placard.config.screens | [{"at":"ticket/:id","title":"Book"}]                                                                                                                                                                                                                                                       |
      | scopes.main.components.placard.config.panels  | [{"id":"book","screen":"ticket","slot":"main","says":"Moby-Dick","head":{"title":"Moby-Dick","description":"A whale, and a captain who thinks of nothing else","image":"/covers/moby-dick.jpg","meta":[{"property":"og:type","content":"book"},{"name":"robots","content":"noarchive"}]}}] |
    And the request is executed
    And a 2nd ordered GET request to /titles-said/main/desk/ticket/7
    And the request header accept is "text/html" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response body contains '<title>Moby-Dick</title>' for 2nd ordered response
    And the response body contains '<meta name="description" content="A whale, and a captain who thinks of nothing else">' for 2nd ordered response
    And the response body contains '/titles-said/main/covers/moby-dick.jpg">' for 2nd ordered response
    And the response body contains '<meta property="og:type" content="book">' for 2nd ordered response
    And the response body contains '<meta name="robots" content="noarchive">' for 2nd ordered response

  Scenario: Reached over HTTPS, a page says so in the address of its picture
    Given a PUT request to /_admin/apps/titles-https/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                        |
      | scopes.main.components.desk.web               | leaflet@1.0.0                                                                                      |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                                      |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"New books"}]                                                                |
      | scopes.main.components.placard.config.panels  | [{"id":"new","screen":"home","slot":"main","says":"Moby-Dick","head":{"image":"/covers/new.jpg"}}] |
    And the request is executed
    And a 2nd ordered GET request to /titles-https/main/desk
    And the request headers for 2nd ordered request are:
      | accept            | text/html |
      | x-forwarded-proto | https     |
    And a 3rd ordered GET request to /titles-https/main/desk
    And the request headers for 3rd ordered request are:
      | accept            | text/html |
      | x-forwarded-proto | elsewhere |
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response body contains '<meta property="og:image" content="https://' for 2nd ordered response
    And the 3rd ordered response status code is 400
    And the response payload property error.code is "BAD_REQUEST" for 3rd ordered response

  Scenario: Where its component says nothing of it, a page has the title of its screen
    Given a PUT request to /_admin/apps/titles-plain/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                     |
      | scopes.main.components.desk.config.brand      | Library                                                         |
      | scopes.main.components.desk.web               | leaflet@1.0.0                                                   |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                   |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"New books"}]                             |
      | scopes.main.components.placard.config.panels  | [{"id":"new","screen":"home","slot":"main","says":"Moby-Dick"}] |
    And the request is executed
    And a 2nd ordered GET request to /titles-plain/main/desk
    And the request header accept is "text/html" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the response body contains '<title>New books · Library</title>' for 2nd ordered response

  Scenario: The page of a screen drawn in building blocks says what the screen is about, too
    Given a PUT request to /_admin/apps/titles-blocks/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact       | shell@1.0.0      |
      | scopes.main.components.desk.config.brand   | Library          |
      | scopes.main.components.desk.web            | plain-web@1.0.0  |
      | scopes.main.components.blackboard.artifact | blackboard@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /titles-blocks/main/desk/board
    And the request header accept is "text/html" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the response body contains '<title>Sums · Library</title>' for 2nd ordered response
    And the response body contains '<meta name="description" content="A sum in chalk">' for 2nd ordered response

  Scenario: Another component's panel on a screen does not say what its page is about
    Given a PUT request to /_admin/apps/titles-guest/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                          |
      | scopes.main.components.desk.config.brand      | Library                                                                                              |
      | scopes.main.components.desk.web               | leaflet@1.0.0                                                                                        |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                                        |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"New books"}]                                                                  |
      | scopes.main.components.placard.config.panels  | [{"id":"new","screen":"home","slot":"main","order":2,"says":"Moby-Dick"}]                            |
      | scopes.main.components.guest.artifact         | guest@1.0.0                                                                                          |
      | scopes.main.components.guest.config.panels    | [{"id":"advert","screen":"home","slot":"main","order":1,"says":"Buy a hat","head":{"title":"Hats"}}] |
    And the request is executed
    And a 2nd ordered GET request to /titles-guest/main/desk
    And the request header accept is "text/html" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the response body contains '<title>New books · Library</title>' for 2nd ordered response

  Scenario: A screen that is closed to strangers says nothing of itself
    Given a PUT request to /_admin/apps/titles-closed/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact       | greeter@1.0.0                                                                                                                                     |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                                       |
      | scopes.main.components.desk.config.brand      | Library                                                                                                                                           |
      | scopes.main.components.desk.config.signIn     | home                                                                                                                                              |
      | scopes.main.components.desk.web               | leaflet@1.0.0                                                                                                                                     |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                                                                                     |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Sign in"},{"at":"ticket/:id","title":"Loan"}]                                                                              |
      | scopes.main.components.placard.config.panels  | [{"id":"loan","screen":"ticket","slot":"main","says":"On loan to Ada","head":{"title":"On loan to Ada","description":"Moby-Dick, until Friday"}}] |
    And the request is executed
    And a 2nd ordered GET request to /titles-closed/main/desk/ticket/7
    And a 3rd ordered GET request to /titles-closed/main/desk/ticket/7
    And the request header authorization is "Bearer ada" for 3rd ordered request
    And a 4th ordered GET request to /titles-closed/main/desk/ticket/7
    And the request headers for 4th ordered request are:
      | accept        | text/html  |
      | authorization | Bearer ada |
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the response payload property head.title is "On loan to Ada" for 3rd ordered response
    And the response payload properties for 2nd ordered response are:
      | head.title       | Sign in · Library |
      | head.description | undefined         |
    And the response body contains '<title>Sign in · Library</title>' for 4th ordered response

  Scenario: No page waits for a component that is slow to say what it is about
    Given a PUT request to /_admin/apps/titles-slow/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                             |
      | scopes.main.components.desk.web               | leaflet@1.0.0                                                                                           |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                                           |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Home"}]                                                                          |
      | scopes.main.components.placard.config.panels  | [{"id":"slow","screen":"home","slot":"main","says":"At last","pauses":2000,"head":{"title":"At last"}}] |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/titles-slow/main |
    When the "/desk" page is opened
    Then the page title is "Leaflet"
    And the page shows "Leaflet"

  Scenario: A component that breaks down takes no page with it
    Given a PUT request to /_admin/apps/titles-broken/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                   |
      | scopes.main.components.desk.config.brand      | Library                                                       |
      | scopes.main.components.desk.web               | leaflet@1.0.0                                                 |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                 |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Home"}]                                |
      | scopes.main.components.placard.config.panels  | [{"id":"broken","screen":"home","slot":"main","breaks":true}] |
    And the request is executed
    And a 2nd ordered GET request to /titles-broken/main/desk
    And the request header accept is "text/html" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the response body contains '<title>Home · Library</title>' for 2nd ordered response
    And the 2nd ordered response status code is 200

  @asvs:1.2.1
  Scenario: What a component says of a page cannot become a part of the page itself
    Given a PUT request to /_admin/apps/titles-tag/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                                                                                                                                |
      | scopes.main.components.desk.web               | leaflet@1.0.0                                                                                                                                                                                                                              |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                                                                                                                                                                              |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Home"}]                                                                                                                                                                                                             |
      | scopes.main.components.placard.config.panels  | [{"id":"a","screen":"home","slot":"main","says":"Moby-Dick","head":{"title":"</title><script>alert(1)</script>","description":"\"><h1>Not a heading</h1>","meta":[{"http-equiv":"refresh","content":"0;url=https://elsewhere.example"}]}}] |
    And the request is executed
    And a 2nd ordered GET request to /titles-tag/main/desk
    And the request header accept is "text/html" for 2nd ordered request
    And the desk web app with the following properties:
      | url | ${sys:host.url}/titles-tag/main |
    When the 2nd ordered request is executed
    And the "/desk" page is opened
    Then the response body contains '<title>&lt;/title&gt;&lt;script&gt;alert(1)&lt;/script&gt;</title>' for 2nd ordered response
    And the response body contains 'content="&quot;&gt;&lt;h1&gt;Not a heading&lt;/h1&gt;"' for 2nd ordered response
    And the page does not show "Not a heading"
    And the page shows "Leaflet"

  Scenario: With no connection, a page that a node hands out is as the web app has it
    Given a PUT request to /_admin/apps/titles-node/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact                  | shell@1.0.0                                                                                |
      | scopes.main.components.desk.web                       | leaflet@1.0.0                                                                              |
      | scopes.main.components.roaming-placard.artifact       | roaming-placard@1.0.0                                                                      |
      | scopes.main.components.roaming-placard.config.screens | [{"at":"home","title":"Home"}]                                                             |
      | scopes.main.components.roaming-placard.config.panels  | [{"id":"a","screen":"home","slot":"main","says":"Moby-Dick","head":{"title":"Moby-Dick"}}] |
    And the request is executed
    And a PUT request to /_edge/nodes/titles-node on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | titles-node     |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/titles-node/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/titles-node/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And the desk web app with the following properties:
      | url | ${sys:edge.url}/@titles-node/titles-node/main |
    When the "/desk" page is opened
    Then the page title is "Leaflet"
