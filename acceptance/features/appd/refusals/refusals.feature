Feature: Whoever is refused hears which part was wrong, however many components are in between
  A person fills in a form of one team, and that team asks another, whose rule it is. The rule is written
  down once, where it belongs, and so is what it says of the part that is wrong. The team in between hands
  that on without a line of its own. Where its form has another name for the part, it says so.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |

  Scenario: What a component is refused reaches the person as it was said
    Given a PUT request to /_admin/apps/refusals-form/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.lender.artifact | lender@1.0.0       |
      | scopes.main.components.desk.artifact   | lending-desk@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /refusals-form/main/loans
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | book | emma |
      | days | 40   |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 422
    And the response payload properties for 2nd ordered response are:
      | error.code        | REFUSED                       |
      | error.message     | Nobody has a book for so long |
      | error.fields.days | Thirty at most                |
      | error.why         | too-long                      |

  Scenario: A form that has another name for the part shows it under its own
    Given a PUT request to /_admin/apps/refusals-parcel/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.lender.artifact | lender@1.0.0       |
      | scopes.main.components.desk.artifact   | lending-desk@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /refusals-parcel/main/parcels
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | to        | 1 Mill Lane |
      | loan.book | persuasion  |
      | loan.days | 60          |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 422
    And the response payload properties for 2nd ordered response are:
      | error.message             | Nobody has a book for so long |
      | error.fields['loan.days'] | Thirty at most                |
      | error.fields.days         | undefined                     |
      | error.why                 | too-long                      |

  Scenario: Somebody who only looks is told the same each time, and something else once it is so
    Given a PUT request to /_admin/apps/refusals-look/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.lender.artifact | lender@1.0.0       |
      | scopes.main.components.desk.artifact   | lending-desk@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /refusals-look/main/loans?book=villette&days=31
    And the 2nd ordered request is executed
    And a 3rd ordered GET request to /refusals-look/main/loans?book=villette&days=31
    And a 4th ordered POST request to /refusals-look/main/loans
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | book | villette |
      | days | 14       |
    And a 5th ordered GET request to /refusals-look/main/loans?book=villette&days=7
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 3rd ordered response status code is 422
    And the response payload properties for 3rd ordered response are:
      | error.fields.days | Thirty at most |
      | error.why         | too-long       |
    And the 4th ordered response status code is 201
    And the 5th ordered response status code is 409
    And the response payload properties for 5th ordered response are:
      | error.message | Somebody has it |
      | error.why     | lent            |
      | error.fields  | undefined       |

  Scenario: A device that cannot reach the origin says the same
    Given a PUT request to /_admin/apps/refusals-device/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.lender.artifact | lender@1.0.0       |
      | scopes.main.components.desk.artifact   | lending-desk@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/refusals-device on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | refusals-device |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/refusals-device/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/refusals-device/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@refusals-device/refusals-device/main/loans on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | book | shirley |
      | days | 40      |
    And a 5th ordered POST request to /@refusals-device/refusals-device/main/parcels on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | loan.book | shirley |
      | loan.days | 40      |
    When the 4th ordered request is executed on edge
    And the 5th ordered request is executed on edge
    Then the 4th ordered response status code is 422 on edge
    And the response payload properties for 4th ordered response on edge are:
      | error.message     | Nobody has a book for so long |
      | error.fields.days | Thirty at most                |
      | error.why         | too-long                      |
    And the 5th ordered response status code is 422 on edge
    And the response payload properties for 5th ordered response on edge are:
      | error.fields['loan.days'] | Thirty at most |
      | error.fields.days         | undefined      |
      | error.why                 | too-long       |
