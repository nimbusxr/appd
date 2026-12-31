Feature: An application is changed as it stands, by somebody who has no file of it
  An application is made with a file, and changed by commands afterwards, by several people. So the file that somebody has at home may be
  an old one. appd gives the application back as such a file, as it is at that moment, and opens it in an editor: what somebody saves there is
  applied. If somebody else changed the application meanwhile, nothing is, and nobody's change is lost without a word.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 2m                    |

  Scenario: What an application is made of now is printed as a file, a key only by its name
    Given a POST request to /_admin/apps/edit-printed/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                         | tickets@1.0.0                      |
      | config.says                      | first                              |
      | config.outside.texts.url         | http://models.localhost:8086/texts |
      | config.outside.texts.key.$secret | made-up/another-one                |
    And the request is executed
    When the appd command is run with 'get edit-printed'
    Then the appd command's output is:
      """
      application: edit-printed
      components:
        tickets:
          artifact: tickets@1.0.0
          config:
            outside:
              texts:
                key: { $secret: made-up/another-one }
                url: http://models.localhost:8086/texts
            says: first
      """

  Scenario: Somebody changes a setting in their editor, and it counts once they close it
    Given a POST request to /_admin/apps/edit-saved/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact    | tickets@1.0.0 |
      | config.says | first         |
    And the request is executed
    And the editing command with the following properties:
      | command    | ../framework/cli/appd                    |
      | dir        | ..                                       |
      | timeout    | 2m                                       |
      | env.EDITOR | sed -i.bak 's/says: first/says: second/' |
    When the editing command is run with 'edit edit-saved'
    And a 2nd ordered POST request to /edit-saved/main/tickets
    And a request payload using an application/json empty content template for 2nd ordered request
    And the 2nd ordered request is executed
    Then the editing command's exit code is 0
    And the response payload property says is 'second' for 2nd ordered response

  Scenario: Whoever closes the editor without a change has changed nothing
    Given a POST request to /_admin/apps/edit-closed/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact    | tickets@1.0.0 |
      | config.says | first         |
    And the request is executed
    And the looking command with the following properties:
      | command    | ../framework/cli/appd |
      | dir        | ..                    |
      | timeout    | 2m                    |
      | env.EDITOR | true                  |
    When the looking command is run with 'edit edit-closed'
    Then the looking command's output contains 'nothing was changed'

  # The editor of this one takes its time: before it is closed, somebody else sets something.
  Scenario: Where somebody else was quicker nothing is applied, and what was written is kept
    Given a POST request to /_admin/apps/edit-meanwhile/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact    | tickets@1.0.0 |
      | config.says | first         |
    And the request is executed
    And the slower command with the following properties:
      | command    | ../framework/cli/appd                                                                                                        |
      | dir        | ..                                                                                                                           |
      | timeout    | 2m                                                                                                                           |
      | env.EDITOR | framework/cli/appd apply acceptance/features/appd/management/edit-meanwhile.yaml && sed -i.bak 's/says: first/says: second/' |
    When the slower command is run with 'edit edit-meanwhile'
    And a 2nd ordered POST request to /edit-meanwhile/main/tickets
    And a request payload using an application/json empty content template for 2nd ordered request
    And the 2nd ordered request is executed
    Then the slower command's exit code is 1
    And the slower command's error output contains 'was changed since'
    And the slower command's error output contains 'What you wrote is in'
    And the response payload property says is 'meanwhile' for 2nd ordered response
