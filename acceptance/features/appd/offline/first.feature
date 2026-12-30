Feature: A node asks another node before it asks the origin
  Whoever is in one building can reach each other, also when the way out is gone. If each
  handheld then decided for itself, two people would be given the same job. So the operator may
  say that a node asks another first: the machine in the building. It passes on what it is
  asked while it can reach the origin, and decides for everybody in the building while it
  cannot. If it is gone, the next one named is asked, then the origin, and only where nothing
  answers does a handheld decide by itself. Then, and not before, its apps say that it is offline.

  In every scenario the machines and the handhelds are programs of their own, a turn is given to
  one person only, and the origin ends up with every turn people were told of: the same ticket
  and the same receipt.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the building command with the following properties:
      | command | mise exec -- node building.mjs |
      | dir     | scenes                         |
      | timeout | 2m                             |

  Scenario: With the way out gone, the machine in the building decides for both handhelds
    Given a PUT request to /_admin/apps/first-out/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'out first-out'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 a, 3 b, 4 a |
      | link    | up                 |
      | origin  | 1 a                |
      | settled | 4                  |
      | rung    | 4                  |
      | same    | true               |

  Scenario: A handheld that walks to where nothing answers goes on from what the building knew
    Given a PUT request to /_admin/apps/first-dark/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'dark first-dark'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 a, 3 b, 4 a |
      | alone   | 5 b                |
      | after   | 6 a                |
      | settled | 6                  |
      | rung    | 6                  |
      | same    | true               |

  Scenario: Whoever uses a handheld is offline while it decides by itself, and not while the machine in the building does
    An app shows how its connection is, and how much will be sent once it is back. What the machine took,
    the machine sends. Whoever sits at a screen that the machine itself serves is not offline either.
    Given a PUT request to /_admin/apps/first-gone/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'gone first-gone'
    Then the building command's output has the following properties:
      | told     | 1 a, 2 a, 3 b, 4 a            |
      | handheld | up, 0 to send, not offline    |
      | machine  | up, 3 to send, not offline    |
      | alone    | 5 a: down, 1 to send, offline |
      | back     | up, 0 to send, not offline    |
      | settled  | 5                             |
      | rung     | 5                             |
      | same     | true                          |

  Scenario: What a handheld did alone reaches the machine while it is telling the origin of the rest, and is counted once
    Given a PUT request to /_admin/apps/first-late/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'late first-late'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 a, 3 b, 4 a |
      | settled | 5                  |
      | rung    | 5                  |
      | same    | true               |

  Scenario: What the machine and a handheld both did, because the machine's answer was lost, is counted once when they reach each other again
    Given a PUT request to /_admin/apps/first-unheard/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'unheard first-unheard'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 a, 3 b, 4 a |
      | alone   | 5 a                |
      | both    | 5, 5               |
      | counted | 5, 5, 5            |
      | settled | 5                  |
      | rung    | 5                  |
      | same    | true               |

  Scenario: What both did is counted once at the origin, though the two never reach each other again
    Given a PUT request to /_admin/apps/first-parted/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'parted first-parted'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 a, 3 b, 4 a |
      | alone   | 5 a                |
      | both    | 5, 5               |
      | settled | 5                  |
      | rung    | 5                  |
      | same    | true               |

  Scenario: The machine breaks for good while the way out is gone, and nothing people did is lost
    Given a PUT request to /_admin/apps/first-broken/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'broken first-broken'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 a, 3 b, 4 a |
      | settled | 4                  |
      | rung    | 4                  |
      | same    | true               |

  Scenario: The origin says nothing for a while, and the machine still answers whoever asks through it
    A line that is dead looks like one that is slow. The machine asks the origin something for a handheld and
    waits. If it waited longer than the handheld does, the handheld would take the machine for gone, and
    give somebody a turn that another person has.
    Given a PUT request to /_admin/apps/first-silent/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'silent first-silent'
    Then the building command's output has the following properties:
      | asked | true |
      | twice | 0    |
      | all   | true |
      | same  | true |

  Scenario: The origin is still at a change when the machine takes its copy, and the change is at the machine once
    The origin takes longer than anybody waits, so the machine decides by itself. The copy that it
    takes next has the change in it already, and the origin has not said so yet.
    Given a PUT request to /_admin/apps/first-busy/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'busy first-busy'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 b |
      | box     | 1 a, 2 b |
      | rings   | 2        |
      | settled | 2        |
      | rung    | 2        |
      | same    | true     |

  Scenario: Another handheld brings the origin's copy of a change that the machine made as well, and it is at the machine once
    The origin did it and nobody heard of that, so the machine did it too. The other handheld asked
    the origin itself meanwhile. Once the way out is gone, the machine hears from it.
    Given a PUT request to /_admin/apps/first-brought/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'brought first-brought'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 b |
      | box     | 1 a, 2 b |
      | rings   | 2        |
      | settled | 2        |
      | rung    | 2        |
      | same    | true     |

  Scenario: While the machine changes hands, a change waits for it, and nobody has to wait to look
    A building may have several machines that are one, and another goes on when one dies. For as
    long as that takes it answers that it changes hands. If a handheld decided for itself
    meanwhile, two people could be given the same turn. So they could if it asked the origin
    before the origin has heard what the machine decided. Once it has, nobody waits.
    Given a PUT request to /_admin/apps/first-hands/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'hands first-hands'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 a, 3 b, 4 a |
      | looks   | true               |
      | waited  | true               |
      | after   | 5 b                |
      | next    | 6 b                |
      | direct  | true               |
      | settled | 8                  |
      | same    | true               |

  Scenario: The machine stands still before it has told the origin what it decided, and a change waits for it
    The handhelds reach the origin again, and the machine does not yet. If a handheld took it for gone as soon as it
    says nothing, the origin would give somebody a turn that another person in the building has.
    Given a PUT request to /_admin/apps/first-still/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'still first-still'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 a, 3 b, 4 a |
      | looks   | 4                  |
      | after   | 5 b                |
      | waited  | true               |
      | origin  | 1 a                |
      | settled | 5                  |
      | rung    | 5                  |
      | same    | true               |

  Scenario: The machine is there again while a handheld still asks round: it asks once more, and does not decide itself
    Given a PUT request to /_admin/apps/first-handed/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'handed first-handed'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 a, 3 b, 4 a |
      | after   | 5 b                |
      | next    | 6 a                |
      | settled | 6                  |
      | same    | true               |

  Scenario: One of the machine's addresses goes, and another that was away before is asked
    The machine of a building answers at several addresses. A handheld asks the first that is there,
    and does not look after the others meanwhile. One that was away when it last asked may be back.
    Given a PUT request to /_admin/apps/first-returned/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'returned first-returned'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 a, 3 b, 4 a |
      | after   | 5 a, 6 b           |
      | settled | 6                  |
      | same    | true               |

  Scenario: The origin is not asked before the machine has told it what it decided, whichever address says that it changes hands
    Given a PUT request to /_admin/apps/first-unmet/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'unmet first-unmet'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 a, 3 b, 4 a |
      | after   | 5 b, 6 a           |
      | settled | 6                  |
      | same    | true               |

  Scenario: A second machine goes on from where the first one broke
    Given a PUT request to /_admin/apps/first-spare/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'spare first-spare'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 a, 3 b, 4 a |
      | heard   | 1 a, 2 a, 3 b, 4 a |
      | spare   | 5 b                |
      | settled | 5                  |
      | rung    | 5                  |
      | same    | true               |

  Scenario: What a machine gave somebody stays with them when it is out of reach a moment later
    Given a PUT request to /_admin/apps/first-stays/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'stays first-stays'
    Then the building command's output has the following properties:
      | told    | 1 a, 2 a, 3 b, 4 a      |
      | sees    | 1 a, 2 a, 3 b, 4 a, 5 a |
      | ring    | 5                       |
      | alone   | 6 a                     |
      | settled | 6                       |
      | rung    | 6                       |
      | same    | true                    |

  Scenario: What one machine did is in the copies of the others, and is not done there a second time
    Given a PUT request to /_admin/apps/first-copied/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'copied first-copied'
    # Nobody who is there can say which turn was the one that nobody heard of. That it was given is certain.
    Then the building command's output has the following properties:
      | second     | 1 a, 2 a, 3 b, 4 a, 5 b, 6 b, 7 a      |
      | third      | 1 a, 2 a, 3 b, 4 a, 5 b, 6 b, 7 a, 8 b |
      | rings      | 7, 8                                   |
      | after      | 9 a                                    |
      | settled    | 9                                      |
      | rung       | 9                                      |
      | same       | true                                   |
      | later      | applied, true                          |
      | everywhere | true                                   |

  Scenario: The first machine was only out of reach, and goes on with what the second one had from it
    Given a PUT request to /_admin/apps/first-apart/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'apart first-apart'
    Then the building command's output has the following properties:
      | second     | 1 a, 2 a, 3 b, 4 a, 5 b, 6 b, 7 a      |
      | first      | 1 a, 2 a, 3 b, 4 a, 5 b, 6 b, 7 a, 8 b |
      | rings      | 7, 8                                   |
      | after      | 9 a                                    |
      | settled    | 9                                      |
      | rung       | 9                                      |
      | same       | true                                   |
      | later      | applied, true                          |
      | everywhere | true                                   |

  Scenario: The first machine broke before anybody heard its answer, and the origin was asked before it heard of that
    Given a PUT request to /_admin/apps/first-outside/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'outside first-outside'
    Then the building command's output has the following properties:
      | settled    | 7    |
      | rung       | 7    |
      | same       | true |
      | everywhere | true |

  Scenario: The machine breaks while the way out is there, and the handhelds ask the origin
    Given a PUT request to /_admin/apps/first-direct/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'direct first-direct'
    Then the building command's output has the following properties:
      | origin | 1 a, 2 b |
      | same   | true     |

  Scenario: What depends on the device depends on the one that asks, not on the machine it asks
    Given a PUT request to /_admin/apps/first-whose/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.known.artifact | doorkeeper@1.0.0              |
      | scopes.main.components.known.config   | {"devices":["first-whose-a"]} |
      | scopes.main.components.turns.artifact | turns@1.0.0                   |
      | scopes.main.components.turns.when     | ["known"]                     |
    And the request is executed
    When the building command is run with 'whose first-whose'
    Then the building command's output has the following properties:
      | up     | 201, 403 |
      | down   | 201, 403 |
      | held   | 0        |
      | origin | 1 a, 2 a |

  @asvs:12.3.5
  Scenario: A machine the operator did not enrol for the same place is not asked
    Given a PUT request to /_admin/apps/first-stranger/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
      | scopes.elsewhere.components           | {}          |
    And the request is executed
    When the building command is run with 'stranger first-stranger'
    Then the building command's output has the following properties:
      | asked   | false                                                                                         |
      | problem | is not a node the operator enrolled for a scope this one holds, as far as the origin has said |
      | origin  | 1 a                                                                                           |
      | same    | true                                                                                          |

  @asvs:12.3.3
  Scenario: Somebody who listens between the two reads nothing, and what they change is not taken
    Given a PUT request to /_admin/apps/first-heard/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'heard first-heard'
    Then the building command's output has the following properties:
      | passed  | true  |
      | read    | []    |
      | changed | false |
      | settled | 5     |
      | rung    | 5     |
      | same    | true  |

  @asvs:12.3.5
  Scenario: What somebody recorded between the two is refused when it is sent again, whatever became of it the first time
    Given a PUT request to /_admin/apps/first-again/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.turns.artifact | turns@1.0.0 |
    And the request is executed
    When the building command is run with 'again first-again'
    Then the building command's output has the following properties:
      | first   | NOT_ENROLLED, answered |
      | again   | AGAIN, SAID_BEFORE     |
      | box     | 1 a, 2 a, 3 b, 4 a     |
      | settled | 4                      |
      | rung    | 4                      |
      | same    | true                   |
