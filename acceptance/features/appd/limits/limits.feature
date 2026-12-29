@isolated
Feature: A component that takes too much is ended, and nobody else is
  The components of many teams run side by side, on one machine and in one process. One that never
  stops computing, or that asks for ever more memory, would take the machine from all the others.
  So what a component may take for one request is limited: how many steps it computes, and how much
  memory it has. A component that takes more is ended, and with it that one request. It holds
  wherever a component runs. An operator may give a component more, or less, in its composition.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the scene command with the following properties:
      | command | mise exec -- node limits.mjs |
      | dir     | scenes                       |
      | timeout | 3m                           |

  @asvs:15.2.2
  Scenario: One that never stops computing is ended, and the others are answered
    Given the scene command is run with 'open limits-forever'
    When the scene command is run with 'ask limits-forever forever'
    Then the scene command's output has the following properties:
      | status | 502                                                                                |
      | error  | component trapped: it took more than the 2000 million steps it has for one request |
      | others | answered                                                                           |
      | waited | not long                                                                           |
      | after  | 200                                                                                |

  @asvs:15.2.2
  Scenario: Copying the same memory over and over is computing too
    Given the scene command is run with 'open limits-copies'
    When the scene command is run with 'ask limits-copies copies'
    Then the scene command's output has the following properties:
      | status | 502                                                                                |
      | error  | component trapped: it took more than the 2000 million steps it has for one request |
      | others | answered                                                                           |
      | waited | not long                                                                           |
      | after  | 200                                                                                |

  @asvs:15.2.2
  Scenario: So is asking the host the same thing for ever
    Given the scene command is run with 'open limits-asks'
    When the scene command is run with 'ask limits-asks asks'
    Then the scene command's output has the following properties:
      | status | 502                                                                                |
      | error  | component trapped: it took more than the 2000 million steps it has for one request |
      | others | answered                                                                           |
      | waited | not long                                                                           |
      | after  | 200                                                                                |

  @asvs:15.2.2
  Scenario: One that asks for ever more memory is given no more than it may have
    Given the scene command is run with 'open limits-memory'
    When the scene command is run with 'ask limits-memory memory --times 4'
    Then the scene command's output has the following properties:
      | status | 502      |
      | others | answered |
      | waited | not long |
      | after  | 200      |

  @asvs:15.2.2
  Scenario: One in a language whose data is not in its memory is given no more either
    Given the scene command is run with 'open limits-kotlin --artifact greedy-kotlin@1.0.0'
    When the scene command is run with 'ask limits-kotlin memory'
    Then the scene command's output has the following properties:
      | status | 502                                                                                |
      | error  | component trapped: it took more than the 2000 million steps it has for one request |
      | others | answered                                                                           |
      | waited | not long                                                                           |
      | after  | 200                                                                                |

  @asvs:15.2.2
  Scenario: What many requests at once make a component keep is ended with them, and what it stored stays
    Given the scene command is run with 'open limits-many --artifact greedy-kotlin@1.0.0'
    When the scene command is run with 'ask limits-many memory --times 8'
    Then the scene command's output has the following properties:
      | status | 502      |
      | others | answered |
      | waited | not long |
      | after  | 200      |
      | stored | is there |

  Scenario: A component that keeps a little of every request goes on
    Given the scene command is run with 'open limits-keeps --artifact greedy-kotlin@1.0.0'
    When the scene command is run with 'ask limits-keeps keeps --rounds 375'
    Then the scene command's output has the following properties:
      | status | 200      |
      | error  | null     |
      | others | answered |
      | after  | 200      |

  @asvs:15.2.2
  Scenario: One that brings a second memory is refused when it is published
    Given a PUT request to /_admin/artifacts/two-memories/1.0.0
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | manifest.name    | two-memories                                                                 |
      | manifest.version | 1.0.0                                                                        |
      | wasm             | AGFzbQEAAAABBAFgAAADAgEABQUCAAEAAQcYAgZtZW1vcnkCAAthcHBkX2hhbmRsZQAACgQBAgAL |
    When the request is executed
    Then the response status code is 400
    And the response payload properties are:
      | error.code    | BAD_COMPONENT                                         |
      | error.message | two-memories@1.0.0: it has 2 memories, and may have 1 |

  Scenario: What takes long and comes to an end is done
    Given the scene command is run with 'open limits-long'
    When the scene command is run with 'ask limits-long count --million 30'
    Then the scene command's output has the following properties:
      | status | 200      |
      | error  | null     |
      | others | answered |

  @one-thread
  Scenario: Whoever asks for little is answered before one that computes for long, on the same thread
    Given the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the helper command is run with 'send acceptance/features/appd/limits/one-thread.json --to ${sys:one-thread.url}'
    When the helper command is run with 'overlap acceptance/features/appd/limits/counts-for-long.json acceptance/features/appd/limits/asks-a-little.json --to ${sys:one-thread.url}'
    Then the helper command's output has the following properties:
      | first.status     | 200    |
      | second.status    | 200    |
      | second.body.fine | true   |
      | answered[0]      | second |
      | answered[1]      | first  |

  @one-thread
  Scenario: Whoever wants to change a record still waits until the change before theirs is done
    Given the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the helper command is run with 'send acceptance/features/appd/limits/one-record.json --to ${sys:one-thread.url}'
    When the helper command is run with 'overlap acceptance/features/appd/limits/adds-for-long.json acceptance/features/appd/limits/adds-at-once.json --to ${sys:one-thread.url}'
    Then the helper command's output has the following properties:
      | first.body.sum  | 1      |
      | second.body.sum | 2      |
      | answered[0]     | first  |
      | answered[1]     | second |

  Scenario: An operator gives a component more, and it does what it could not do before
    Given the scene command is run with 'open limits-more --limits {"steps":20000}'
    When the scene command is run with 'ask limits-more count --million 300'
    Then the scene command's output has the following properties:
      | status | 200      |
      | error  | null     |
      | others | answered |

  Scenario: An operator gives a component less, and it is ended sooner
    Given the scene command is run with 'open limits-less --limits {"steps":100}'
    When the scene command is run with 'ask limits-less count --million 100'
    Then the scene command's output has the following properties:
      | status | 502                                                                               |
      | error  | component trapped: it took more than the 100 million steps it has for one request |

  Scenario: No component is given all of the machine
    Given a PUT request to /_admin/apps/limits-all/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greedy.artifact     | greedy@1.0.0 |
      | scopes.main.components.greedy.limits.steps | 900000       |
    When the request is executed
    Then the response status code is 400
    And the response payload properties are:
      | error.code    | BAD_LIMITS                                                      |
      | error.message | "greedy" cannot be given 900000 million steps: from 1 to 100000 |

  @asvs:15.2.2
  Scenario: At a node with no connection it is ended as well, and the node goes on
    Given the scene command is run with 'open limits-node --node'
    When the scene command is run with 'ask limits-node forever --node --patience 40'
    Then the scene command's output has the following properties:
      | status | 502      |
      | others | answered |
      | after  | 200      |

  @asvs:15.2.2
  Scenario: Nor is it given more memory there, whatever language it is written in
    Given the scene command is run with 'open limits-node-kotlin --artifact greedy-kotlin@1.0.0 --node'
    When the scene command is run with 'ask limits-node-kotlin memory --times 8 --node'
    Then the scene command's output has the following properties:
      | status | 502      |
      | others | answered |
      | waited | not long |
      | after  | 200      |
      | stored | is there |

  @asvs:15.2.2
  Scenario: In a browser with no connection it is ended as well, and what is beside it is shown
    Given a PUT request to /_admin/apps/limits-browser/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                                                                                                               |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                                                  |
      | scopes.main.components.desk.web               | hartwell-web@1.0.0                                                                                                                                           |
      | scopes.main.components.placard.artifact       | roaming-placard@1.0.0                                                                                                                                        |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Desk"}]                                                                                                                               |
      | scopes.main.components.placard.config.panels  | [{"id":"stuck","screen":"home","slot":"main","order":1,"forever":true},{"id":"said","screen":"home","slot":"main","order":2,"says":"The lift is out again"}] |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/limits-browser/main |
    And the "/desk" page is opened
    And within 30s the page shows "Works without a connection."
    And the browser is offline
    When the page is reloaded
    Then the page shows "Offline. This device goes on working."
    And the page shows "The lift is out again"
