Feature: An answer is no longer on the way than it has to be
  What a component says goes to a phone in somebody's hand, often over a poor connection. So data is
  sent with nothing in it for the eye, and where it is long it is packed for whoever says that they can
  unpack it. What is read is the same.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |

  Scenario: A long answer is packed for whoever can unpack it, and for nobody else
    Given a PUT request to /_admin/apps/answers-long/composition
    And a request payload using an application/json payloads/long-answer.json resource
    And the request is executed
    And a 2nd ordered GET request to /answers-long/main/desk
    And the request header accept-encoding is "gzip, deflate, br" for 2nd ordered request
    And a 3rd ordered GET request to /answers-long/main/desk
    And a 4th ordered GET request to /answers-long/main/desk
    And the request header accept-encoding is "br, gzip;q=0" for 4th ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the response headers for 2nd ordered response are:
      | content-encoding | gzip                    |
      | vary             | accept, accept-encoding |
    And the response header content-encoding is missing for 3rd ordered response
    And the response header vary is "accept, accept-encoding" for 3rd ordered response
    And the response body contains '"text":"The first of thirty"' for 3rd ordered response
    And the response header content-encoding is missing for 4th ordered response
    And the response body contains '"text":"The first of thirty"' for 4th ordered response

  Scenario: A short one is sent as it is
    Given a PUT request to /_admin/apps/answers-short/composition
    And a request payload using an application/json empty content template
    And the request payload property scopes.main.components.greedy.artifact is "greedy@1.0.0"
    And the request is executed
    And a 2nd ordered GET request to /answers-short/main/greedy
    And the request header accept-encoding is "gzip" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the response header content-encoding is missing for 2nd ordered response
    And the response body contains '"fine":true' for 2nd ordered response

  Scenario: An answer that is said again is right for those who can unpack it, and for those who cannot
    Given a PUT request to /_admin/apps/answers-again/composition
    And a request payload using an application/json payloads/long-answer.json resource
    And the request is executed
    And a 2nd ordered GET request to /answers-again/main/desk
    And the request header accept-encoding is "gzip" for 2nd ordered request
    And a 3rd ordered GET request to /answers-again/main/desk
    And a 4th ordered GET request to /answers-again/main/desk
    And the request header accept-encoding is "gzip" for 4th ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the helper command is run with 'until /answers-again/main/desk "panels.29.blocks.0.text=The last of thirty"'
    Then the response header content-encoding is "gzip" for 2nd ordered response
    And the response header content-encoding is missing for 3rd ordered response
    And the response payload property panels[29].blocks[0].text is "The last of thirty" for 3rd ordered response
    And the response header content-encoding is "gzip" for 4th ordered response
    And the helper command's output has the following properties:
      | panels[29].blocks[0].text | The last of thirty |

  Scenario: A page that is open hears of a change at once, though its browser takes what is packed
    Given a PUT request to /_admin/apps/answers-open/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0      |
      | scopes.main.components.desk.web           | guests-web@1.0.0 |
      | scopes.main.components.guestbook.artifact | guestbook@1.0.0  |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/answers-open/main |
    And the "/desk" page is opened
    And the page shows "Letters"
    And a 2nd ordered POST request to /answers-open/main/lines
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name | Emma             |
      | says | A lovely evening |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 201
    And within 2s the page shows "A lovely evening"

  Scenario: Nothing is packed for a page of another address, which could tell from the length what it may not read
    Given a PUT request to /_admin/apps/answers-page/composition
    And a request payload using an application/json payloads/long-answer.json resource
    And the request is executed
    And a 2nd ordered GET request to /answers-page/main/desk
    And the request headers for 2nd ordered request are:
      | accept-encoding | gzip       |
      | sec-fetch-site  | cross-site |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response header content-encoding is missing for 2nd ordered response
    And the response header vary is "accept, accept-encoding" for 2nd ordered response

  Scenario: A node on a device has a long answer from the origin, and hands it on as it was written
    Given a PUT request to /_admin/apps/answers-node/composition
    And a request payload using an application/json payloads/long-answer.json resource
    And the request is executed
    And a PUT request to /_edge/nodes/answers-node on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | answers-node    |
    And the request is executed on edge
    And a 2nd ordered GET request to /@answers-node/answers-node/main/desk on edge
    When the 2nd ordered request is executed on edge
    Then the 2nd ordered response status code is 200 on edge
    And the response header content-encoding is missing for 2nd ordered response on edge
    And the response payload property panels[29].blocks[0].text is "The last of thirty" for 2nd ordered response on edge
