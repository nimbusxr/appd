@compilers
Feature: A component may be written in any language that compiles to WebAssembly
  The same small component, once in each language: it counts, looks at the clock, rolls a die and
  writes to its log with whatever its language has for that. The host asks it in JSON and is
  answered in JSON. Where a language's libraries expect a system (files, variables, a network),
  they find one that has a clock, some randomness and a log, and nothing else. A component runs
  wherever its team and the composition say, at the origin, on a store's machine and on a
  person's phone, and answers the same.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 5m                    |

  Scenario Outline: A component in <language> runs on a node while it is cut off, <kind>, and at the origin
    Given the appd command is run with 'publish examples/languages/<language>'
    And a PUT request to /_admin/apps/<kind>-<language>/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.tally.artifact | tally-<language>@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /<kind>-<language>/main/tally/visits
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/<kind>-<language> on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}   |
      | app    | <kind>-<language> |
      | scopes | <scopes>          |
    And the request is executed on edge
    And the appd command is run with 'enrol <kind>-<language> <kind>-<language> --node http://127.0.0.1:8790 --scopes main'
    And a 2nd ordered GET request to /@<kind>-<language>/<kind>-<language>/main/tally/visits on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/<kind>-<language>/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/<kind>-<language>/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /@<kind>-<language>/<kind>-<language>/main/tally/visits on edge
    And a 6th ordered POST request to /_edge/nodes/<kind>-<language>/link on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload properties for 6th ordered request on edge are:
      | up | true |
    And a 3rd ordered GET request to /<kind>-<language>/main/tally/visits
    When the 5th ordered request is executed on edge
    And the 6th ordered request is executed on edge
    And the 3rd ordered request is executed
    Then the 5th ordered response status code is 201 on edge
    And the response header x-appd-offline is '"true"' for 5th ordered response on edge
    And the response payload properties for 5th ordered response on edge are:
      | language | <language> |
      | id       | visits     |
      | count    | 2          |
    And the response payload properties for 6th ordered response on edge are:
      | outbox.pending | 0 |
      | outbox.refused | 0 |
    And the response payload properties for 3rd ordered response are:
      | language | <language> |
      | count    | 2          |

    Examples:
      | language       | kind     | scopes    |
      | c              | enrolled | ["main"]  |
      | c              | own      | undefined |
      | cpp            | enrolled | ["main"]  |
      | cpp            | own      | undefined |
      | zig            | enrolled | ["main"]  |
      | zig            | own      | undefined |
      | go             | enrolled | ["main"]  |
      | go             | own      | undefined |
      | rust           | enrolled | ["main"]  |
      | rust           | own      | undefined |
      | kotlin         | enrolled | ["main"]  |
      | kotlin         | own      | undefined |
      | assemblyscript | enrolled | ["main"]  |
      | assemblyscript | own      | undefined |
