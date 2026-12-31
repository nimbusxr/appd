@cloud
Feature: Three edge servers of one building are one node that outlives any of them
  What a whole building depends on runs on three machines there, each with appd and a store that the
  three form together. While the way out is gone they decide for everybody in the building, and tell
  the cloud when it is back. In each of these six people take turns on handhelds that know all three
  servers, the way out goes and comes back, and something is done to the servers meanwhile.
  Afterwards what people were told is compared with what the cloud has: each turn is there, once,
  and it is the turn that a server gave them. A handheld that nobody answers in time gives one alone,
  and that may be another in the end; but it asks the servers again for the next.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the building command with the following properties:
      | command | mise exec -- node acceptance/cloud/edge-servers.mjs |
      | dir     | ..                                                  |
      | timeout | 8m                                                  |
    And the floor command with the following properties:
      | command | mise exec -- node floor.mjs |
      | dir     | scenes                      |
      | timeout | 5m                          |

  Scenario: What leaves the building is swallowed without a word, and nobody waits longer than five seconds
    When the building command is run with 'try silent --seconds 40 --built'
    Then the building command's output has the following properties:
      | right      | true      |
      | failed     | undefined |
      | gone       | 0         |
      | twice      | 0         |
      | renumbered | 0         |

  Scenario: The server in charge loses its power while the way out is gone, and another goes on for it
    When the building command is run with 'try kill --built'
    Then the building command's output has the following properties:
      | right      | true      |
      | failed     | undefined |
      | gone       | 0         |
      | twice      | 0         |
      | renumbered | 0         |

  Scenario: The server in charge is cut off from the other two, and only one side decides
    When the building command is run with 'try cut --built'
    Then the building command's output has the following properties:
      | right      | true      |
      | failed     | undefined |
      | gone       | 0         |
      | twice      | 0         |
      | renumbered | 0         |

  Scenario: All three lose their power, and nothing anybody was told is lost
    When the building command is run with 'try power --seconds 40 --built'
    Then the building command's output has the following properties:
      | right  | true      |
      | failed | undefined |
      | gone   | 0         |
      | twice  | 0         |

  Scenario: Another printer and another key come into the building while people print, and nothing is printed twice or not at all
    When the building command is run with 'try file --built'
    Then the building command's output has the following properties:
      | right      | true      |
      | failed     | undefined |
      | gone       | 0         |
      | twice      | 0         |
      | renumbered | 0         |

  Scenario: The servers are given a new image one after another, and nobody waits longer than three seconds
    When the building command is run with 'try update --built'
    Then the building command's output has the following properties:
      | right      | true                |
      | failed     | undefined           |
      | runs       | edge server, appd 2 |
      | gone       | 0                   |
      | twice      | 0                   |
      | renumbered | 0                   |

  Scenario: In a distribution center nobody is given what somebody else has, though its line and a server are gone
    Given the floor command is run with 'open dc-servers --servers --handhelds devon,rosa'
    And the floor command is run with 'ship dc-servers S-1 coffee=5,mug=2'
    And the floor command is run with 'signal dc-servers building devon rosa --off'
    And the floor command is run with 'work dc-servers devon --handheld'
    And the floor command is run with 'power dc-servers --off'
    And a GET request to /dc-servers/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61'
    And a 2nd ordered GET request to /_admin/apps/dc-servers/claims
    When the floor command is run with 'work dc-servers rosa --handheld'
    And the floor command is run with 'signal dc-servers building devon rosa --on'
    And the request is executed
    And the 2nd ordered request is executed
    And the floor command is run with 'close dc-servers'
    Then the response payload properties are:
      | state             | packing |
      | parts[0].quantity | 5       |
      | parts[1].quantity | 2       |
    And the response payload properties for 2nd ordered response are:
      | claims[0] | undefined |
