Feature: Nobody sends a host more than it takes in
  What a host reads of a request it has in memory, and one process answers everybody. So a request
  carries so much and no more: 4 MB from people, 32 MB from nodes, which tell at once what they
  hold, and from whoever manages the host. What is more is refused while it is still being sent, and
  nothing is set aside because a request says how large it will be. The same holds for whatever a
  host asks of others: they decide how much they answer, not how much of it is read.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the scene command with the following properties:
      | command | mise exec -- node limits.mjs |
      | dir     | scenes                       |
      | timeout | 3m                           |
    And the sender command with the following properties:
      | command | mise exec -- node limits.mjs |
      | dir     | scenes                       |
      | timeout | 3m                           |

  @asvs:15.2.2
  Scenario: A request with too much in it is refused, whatever it says of itself, and the others are answered
    Given the scene command is run with 'open requests-large'
    When the sender command is run with 'send requests-large'
    Then the sender command's output has the following properties:
      | fits     | 200                                             |
      | said     | 413                                             |
      | unsaid   | 413                                             |
      | claimed  | 413                                             |
      | asks     | 413                                             |
      | why      | a request to this address carries at most 4 MB  |
      | nodes    | 413                                             |
      | whyNodes | a request to this address carries at most 32 MB |
      | cut      | soon                                            |
      | others   | "200"                                           |
      | after    | 200                                             |

  @asvs:15.2.2
  Scenario: So it is at a device that has no connection
    Given the scene command is run with 'open requests-node --node'
    When the sender command is run with 'send requests-node --node'
    Then the sender command's output has the following properties:
      | fits     | 200                                             |
      | said     | 413                                             |
      | unsaid   | 413                                             |
      | claimed  | 413                                             |
      | asks     | 413                                             |
      | why      | a request to this address carries at most 4 MB  |
      | nodes    | 413                                             |
      | whyNodes | a request to this address carries at most 32 MB |
      | cut      | soon                                            |
      | others   | "200"                                           |
      | after    | 200                                             |

  @asvs:15.2.2
  Scenario: A component that answers a change with more than is kept of one has failed, once
    Given the scene command is run with 'open requests-says'
    When the scene command is run with 'ask requests-says says --million 9'
    Then the scene command's output has the following properties:
      | status | 502                                      |
      | error  | it answered a change with more than 4 MB |
      | others | answered                                 |

  @asvs:15.2.2
  Scenario: Whoever may manage the host puts no more on it at once either
    When the sender command is run with 'manage requests-managed'
    Then the sender command's output has the following properties:
      | status | 413                                             |
      | why    | a request to this address carries at most 32 MB |

  @asvs:15.2.2
  Scenario: An assistant whose page about itself has no end is turned away
    When the sender command is run with 'page requests-page'
    Then the sender command's output has the following properties:
      | status | 400                        |
      | says   | its page could not be read |
      | cut    | soon                       |

  @asvs:15.2.2
  Scenario: A system that does not stop answering a component has not answered it
    When the sender command is run with 'system requests-system'
    Then the sender command's output has the following properties:
      | status | 502                             |
      | why    | it answered with more than 4 MB |
      | cut    | soon                            |
