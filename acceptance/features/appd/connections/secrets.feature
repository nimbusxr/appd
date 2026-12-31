Feature: A component has a changed secret from its next request on
  A key that expires, or that somebody saw, is changed while people use what goes by it. A component that has a secret in its own
  settings is given the new one from the moment whoever changed it is told so, on every server. Nothing is released for it and
  nothing is started again, and whoever is in the middle of something ends it with the secret they began with.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 2m                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  # What these tickets say is what their component has in its settings: nothing that is a secret should be said like that.
  Scenario: A new secret is used by every request that comes after it, and none that comes meanwhile fails
    Given the appd command is run with 'secret says-new/word first'
    And a POST request to /_admin/apps/says-new/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact            | tickets@1.0.0 |
      | config.says.$secret | says-new/word |
    And the request is executed
    When the helper command is run with 'during /says-new/main/tickets says --body {"before":100,"after":100} --do "appd secret says-new/word second"'
    Then the helper command's output has the following properties:
      | not[0]           | undefined |
      | before.status[0] | 201       |
      | before.status[1] | undefined |
      | before.says[0]   | first     |
      | before.says[1]   | undefined |
      | after.status[0]  | 201       |
      | after.status[1]  | undefined |
      | after.says[0]    | second    |
      | after.says[1]    | undefined |

  Scenario: The secret from before is back with one command
    Given the appd command is run with 'secret says-back/word first'
    And a POST request to /_admin/apps/says-back/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact            | tickets@1.0.0  |
      | config.says.$secret | says-back/word |
    And the request is executed
    And the appd command is run with 'secret says-back/word mistyped'
    When the helper command is run with 'during /says-back/main/tickets says --body {} --do "appd secret says-back/word --back"'
    Then the helper command's output has the following properties:
      | not[0]         | undefined |
      | before.says[0] | mistyped  |
      | after.says[0]  | first     |
      | after.says[1]  | undefined |

  @asvs:13.3.2
  Scenario: Whoever changes a secret is told neither the one before nor the one now
    Given the appd command is run with 'secret says-little/word written-out-7710'
    When the appd command is run with 'secret says-little/word written-out-7711'
    Then the appd command's output has the following properties:
      | secret   | says-little/word |
      | set      | true             |
      | value    | undefined        |
      | later[0] | undefined        |
