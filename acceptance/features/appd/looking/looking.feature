Feature: Whoever only looks can ask what is too long, or too private, for an address
  An address is short, and is written down wherever it passes: in a browser's history, by what stands in
  front of a server, in logs. Somebody who wants to know what would come of a long text, or of a password,
  asks with a QUERY: it only looks, as a GET does, and what it asks is in its body.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |

  Scenario: What is asked in a body is answered by what is in it, and nothing comes of it
    Given a PUT request to /_admin/apps/looking-body/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.lender.artifact | lender@1.0.0       |
      | scopes.main.components.desk.artifact   | lending-desk@1.0.0 |
    And the request is executed
    And a 2nd ordered QUERY request to /looking-body/main/loans
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | book | emma |
      | days | 14   |
    And a 3rd ordered QUERY request to /looking-body/main/loans
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | book | emma |
      | days | 40   |
    And a 4th ordered POST request to /looking-body/main/loans
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | book | emma |
      | days | 21   |
    And a 5th ordered QUERY request to /looking-body/main/loans
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | book | emma |
      | days | 14   |
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload property days is 14 for 2nd ordered response
    And the 3rd ordered response status code is 422
    And the response payload property error.fields.days is "Thirty at most" for 3rd ordered response
    And the 4th ordered response status code is 201
    And the 5th ordered response status code is 409
    And the response payload property error.message is "Somebody has it" for 5th ordered response

  Scenario: A device that cannot reach the origin answers it by itself, and keeps nothing of it
    Given a PUT request to /_admin/apps/looking-device/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.lender.artifact | lender@1.0.0       |
      | scopes.main.components.desk.artifact   | lending-desk@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/looking-device on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | looking-device  |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/looking-device/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered QUERY request to /@looking-device/looking-device/main/loans on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | book | shirley |
      | days | 7       |
    And a 4th ordered POST request to /_edge/nodes/looking-device/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And a 5th ordered QUERY request to /@looking-device/looking-device/main/loans on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | book | shirley |
      | days | 40      |
    And a 6th ordered GET request to /_edge/nodes/looking-device on edge
    When the 3rd ordered request is executed on edge
    And the 4th ordered request is executed on edge
    And the 5th ordered request is executed on edge
    And the 6th ordered request is executed on edge
    Then the response payload property days is 7 for 3rd ordered response on edge
    And the 5th ordered response status code is 422 on edge
    And the response header x-appd-offline is '"true"' for 5th ordered response on edge
    And the response payload property error.fields.days is "Thirty at most" for 5th ordered response on edge
    And the response payload property outbox.pending is 0 for 6th ordered response on edge

  Scenario: Whoever does not say what they send is told so, and nobody guesses
    Given a PUT request to /_admin/apps/looking-unsaid/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.lender.artifact | lender@1.0.0       |
      | scopes.main.components.desk.artifact   | lending-desk@1.0.0 |
    And the request is executed
    And a 2nd ordered QUERY request to /looking-unsaid/main/loans
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 400
    And the response payload property error.message is "a QUERY says what its body is, in its content-type" for 2nd ordered response
