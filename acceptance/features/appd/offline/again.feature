Feature: What could not be done when it arrived is carried out again, as whoever made it
  What people did with no connection, and what came to nothing when it arrived, is kept as a claim. Once what was wrong is
  put right, whoever looks after the application has it carried out after all: nobody has to do their work twice. It is
  still the same change. It is done once, however often that is said, as whoever made it, and by the rules of that moment.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  Scenario: What a component broke down over is done once it is repaired, in the order it was made
    Given the edge service with the following properties:
      | url | ${sys:edge.url} |
    And a PUT request to /_admin/apps/again-repaired/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/again-repaired on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | again-repaired  |
    And the request is executed on edge
    And a 2nd ordered GET request to /@again-repaired/again-repaired/main/cloakroom/hook/one on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/again-repaired/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/again-repaired/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered PUT request to /@again-repaired/again-repaired/main/cloakroom/hook/one/umbrella on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload property note is "dry" for 5th ordered request on edge
    And the 5th ordered request is executed on edge
    And a 6th ordered PUT request to /@again-repaired/again-repaired/main/cloakroom/hook/one/umbrella on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload property note is "wet" for 6th ordered request on edge
    And the 6th ordered request is executed on edge
    # Meanwhile the origin has a version with a fault.
    And a 2nd ordered PUT request to /_admin/apps/again-repaired/composition
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | scopes.main.components.cloakroom.artifact    | cloakroom@1.0.0 |
      | scopes.main.components.cloakroom.config.over | ["umbrella"]    |
    And the 2nd ordered request is executed
    And a 7th ordered POST request to /_edge/nodes/again-repaired/link on edge
    And a request payload using an application/json empty content template for 7th ordered request on edge
    And the request payload properties for 7th ordered request on edge are:
      | up | true |
    And the 7th ordered request is executed on edge
    And the helper command is run with 'until /_admin/apps/again-repaired/claims claims.1.state=failed --each ${sys:edge.url}/_edge/nodes/again-repaired/sync --within 60'
    # And then one without it.
    And a 3rd ordered PUT request to /_admin/apps/again-repaired/composition
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /_admin/apps/again-repaired/claims
    And a 5th ordered GET request to /again-repaired/main/cloakroom/hook/one
    When the appd command is run with 'claims again-repaired --again --component cloakroom'
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the appd command's exit code is 0
    And the appd command's output has the following properties:
      | claims[0].component | main/cloakroom |
      | claims[0].state     | applied        |
      | claims[0].status    | 201            |
      | claims[1].state     | applied        |
      | claims[2]           | undefined      |
    And the response payload property claims[0] is undefined for 4th ordered response
    And the response payload property has.umbrella is "wet" for 5th ordered response

  Scenario: What was refused is done as whoever made it once they may, and the device that asks hears so
    Given a PUT request to /_admin/apps/again-allowed/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.people.artifact       | greeter@1.0.0    |
      | scopes.main.components.on-shift.artifact     | doorkeeper@1.0.0 |
      | scopes.main.components.on-shift.config.allow | ["maya"]         |
      | scopes.main.components.turns.artifact        | turns@1.0.0      |
      | scopes.main.components.turns.when            | ["on-shift"]     |
    And the request is executed
    And the helper command is run with 'replay again-allowed main POST /turns --key acceptance/keys/stranger.json --id 6c0f2f5e-7a43-4c55-8d0e-9b1a2f6d4e01 --body for=one --token ada'
    And a 2nd ordered GET request to /_admin/apps/again-allowed/claims
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/again-allowed/composition
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | scopes.main.components.people.artifact       | greeter@1.0.0    |
      | scopes.main.components.on-shift.artifact     | doorkeeper@1.0.0 |
      | scopes.main.components.on-shift.config.allow | ["ada"]          |
      | scopes.main.components.turns.artifact        | turns@1.0.0      |
      | scopes.main.components.turns.when            | ["on-shift"]     |
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /again-allowed/main/turns
    And the request header authorization is 'Bearer ada' for 4th ordered request
    When the appd command is run with 'claims again-allowed --again 6c0f2f5e-7a43-4c55-8d0e-9b1a2f6d4e01'
    And the helper command is run with 'replay again-allowed main POST /turns --key acceptance/keys/stranger.json --id 6c0f2f5e-7a43-4c55-8d0e-9b1a2f6d4e01 --body for=one --as ada'
    And the 4th ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | claims[0].component | main/turns |
      | claims[0].state     | refused    |
      | claims[0].status    | 403        |
      | claims[0].subject   | ada        |
    And the appd command's output has the following properties:
      | claims[0].state  | applied |
      | claims[0].status | 201     |
    And the helper command's output has the following properties:
      | replay    | applied |
      | body.turn | 1       |
    And the response payload properties for 4th ordered response are:
      | taken[0].for | one       |
      | taken[1]     | undefined |

  Scenario: What nobody but a device says somebody did is not done in their name, however often it is asked
    Given a PUT request to /_admin/apps/again-word/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.people.artifact | greeter@1.0.0 |
      | scopes.main.components.turns.artifact  | turns@1.0.0   |
    And the request is executed
    And the helper command is run with 'replay again-word main POST /turns --key acceptance/keys/stranger.json --id 0d6b8a1c-52f7-4be9-a7d3-3e4c5f60b702 --body for=one --as ada'
    And a 2nd ordered GET request to /again-word/main/turns
    And the request header authorization is 'Bearer ada' for 2nd ordered request
    When the appd command is run with 'claims again-word --again 0d6b8a1c-52f7-4be9-a7d3-3e4c5f60b702'
    And the 2nd ordered request is executed
    Then the appd command's exit code is 1
    And the appd command's output has the following properties:
      | claims[0].state  | held                                                    |
      | claims[0].reason | made as ada (the node's word), who is not signed in now |
    And the response payload property taken[0] is undefined for 2nd ordered response
