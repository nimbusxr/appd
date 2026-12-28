Feature: A component is told what it was sent
  JSON, a page's form, lines of text: whoever sends something says what it is, in its content type, and the component
  that takes it is told. So one address may take more than one kind, and nobody has to guess.

  Here a row of dominoes is tipped by a form, as a page in a browser sends it: `of=3`.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |

  Scenario: A form is read as a form
    Given a PUT request to /_admin/apps/bodies-form/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /bodies-form/main/rows/a/tip
    And a request payload using an application/x-www-form-urlencoded empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of | 3 |
    When the 2nd ordered request is executed
    And the helper command is run with 'until /bodies-form/main/rows/a fell=3 --steady 1'
    Then the 2nd ordered response status code is 201
    And the helper command's output has the following properties:
      | domino[3].runs   | 1    |
      | domino[4].pushed | null |

  Scenario: What was sent to a device that is cut off is read the same way there, and at the origin afterwards
    Given a PUT request to /_admin/apps/bodies-cut/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/bodies-cut on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | bodies-cut      |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/bodies-cut/link on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | up | false |
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /@bodies-cut/bodies-cut/main/rows/a/tip on edge
    And a request payload using an application/x-www-form-urlencoded empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | of | 3 |
    And a 4th ordered GET request to /@bodies-cut/bodies-cut/main/rows/a on edge
    And a 5th ordered POST request to /_edge/nodes/bodies-cut/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | true |
    When the 3rd ordered request is executed on edge
    And the 4th ordered request is executed on edge
    And the 5th ordered request is executed on edge
    And the helper command is run with 'until /bodies-cut/main/rows/a fell=3 --within 30'
    Then the response header x-appd-offline is '"true"' for 3rd ordered response on edge
    And the response payload property domino[1].of is "3" for 4th ordered response on edge
    And the helper command's output has the following properties:
      | domino[1].of   | 3 |
      | domino[3].runs | 1 |
