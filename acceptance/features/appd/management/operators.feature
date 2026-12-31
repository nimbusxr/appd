Feature: Who manages a host is said while it runs
  Whoever manages a host says who else does, and who no longer does. It counts from the moment they are told that it was done,
  on every server, and nothing is started again for it. Only an operator can say so, signed with their key: a team cannot, and
  neither can what carries a token. The last change can be taken back, and one operator is always left.

  Background:
    Given the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 2m                    |
    And the manager command with the following properties:
      | command | mise exec -- node acceptance/scenes/managing.mjs |
      | dir     | ..                                               |
      | timeout | 3m                                               |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  @asvs:13.2.1
  Scenario: Whoever an operator adds manages the host from then on
    Given the appd command is run with 'keygen .data/managing/robin-comes.json'
    When the helper command is run with 'during /_admin/artifacts error.code --as .data/managing/robin-comes.json --do "appd operator add robin-comes --key .data/managing/robin-comes.json"'
    Then the helper command's output has the following properties:
      | not[0]           | undefined   |
      | before.status[0] | 401         |
      | before.code[0]   | UNKNOWN_KEY |
      | after.status[0]  | 200         |
      | after.status[1]  | undefined   |

  @asvs:13.2.1
  Scenario: Whoever an operator removes manages nothing from then on, whichever server they ask
    Given the appd command is run with 'keygen .data/managing/robin-goes.json'
    And the appd command is run with 'operator add robin-goes --key .data/managing/robin-goes.json'
    When the helper command is run with 'during /_admin/artifacts error.code --as .data/managing/robin-goes.json --do "appd operator remove robin-goes"'
    Then the helper command's output has the following properties:
      | not[0]           | undefined   |
      | before.status[0] | 200         |
      | before.status[1] | undefined   |
      | after.status[0]  | 401         |
      | after.status[1]  | undefined   |
      | after.code[0]    | REMOVED_KEY |

  Scenario: An operator who is removed is told whom they had added, and by whom each was is kept
    Given the appd command is run with 'keygen .data/managing/robin-adds.json'
    And the appd command is run with 'keygen .data/managing/kim-added.json'
    And the appd command is run with 'operator add robin-adds --key .data/managing/robin-adds.json'
    And the robin command with the following properties:
      | command      | ../framework/cli/appd          |
      | dir          | ..                             |
      | env.APPD_KEY | .data/managing/robin-adds.json |
    And the robin command is run with 'operator add kim-added --key .data/managing/kim-added.json'
    When the appd command is run with 'operator remove robin-adds'
    Then the appd command's output has the following properties:
      | did       | remove robin-adds |
      | theirs[0] | kim-added         |
      | theirs[1] | undefined         |

  @asvs:8.2.1
  Scenario Outline: <who> makes nobody an operator
    Given the manager command is run with 'open <app>'
    When the manager command is run with 'operator <app> <as> <app>'
    Then the manager command's output has the following properties:
      | status  | 403       |
      | code    | FORBIDDEN |
      | message | <message> |

    Examples:
      | who                           | app      | as                   | message                                                                              |
      | A team that releases there    | op-team  | notes                | this is an operator's to do: the team "notes" releases its own components, and looks |
      | What an operator gave a token | op-token | operator --token all | who the operators are is changed with a signature, and not with a token              |

  @one-thread
  Scenario: The last change is taken back, and whoever was removed by mistake manages the host again
    Given the operator command with the following properties:
      | command      | ../framework/cli/appd |
      | dir          | ..                    |
      | env.APPD_URL | ${sys:one-thread.url} |
    And the robin command with the following properties:
      | command      | ../framework/cli/appd          |
      | dir          | ..                             |
      | env.APPD_URL | ${sys:one-thread.url}          |
      | env.APPD_KEY | .data/managing/robin-back.json |
    And the operator command is run with 'keygen .data/managing/robin-back.json'
    And the operator command is run with 'operator add robin-back --key .data/managing/robin-back.json'
    And the operator command is run with 'operator remove robin-back'
    When the operator command is run with 'operators --back'
    And the robin command is run with 'operators'
    Then the operator command's output has the following properties:
      | did | not remove robin-back |
    And the robin command's output has the following properties:
      | operators[1].name | robin-back |
      | operators[1].by   | operator   |
      | last              | null       |
