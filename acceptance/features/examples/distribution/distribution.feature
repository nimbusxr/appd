Feature: A distribution center
  An application of its own (examples/distribution), and nothing like a shop. The floor team's component
  hands out work and knows no kind of it: each kind is another team's, and so is any that arrives later.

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
    And the floor command with the following properties:
      | command | mise exec -- node floor.mjs |
      | dir     | scenes                      |
      | timeout | 3m                          |

  @compilers
  Scenario: A new kind of work arrives while people work, and leaves when the last of it is done
    Given the floor command is run with 'open dc-kinds --goods mug'
    And the appd command is run with 'publish examples/distribution/extensions/sampling'
    And the appd command is run with 'install dc-kinds reno sampling@1.0.0 --config {"share":100}'
    And the floor command is run with 'ship dc-kinds S-1 mug=2'
    And the floor command is run with 'work dc-kinds devon --times 2'
    And the appd command is run with 'remove dc-kinds reno sampling'
    And a GET request to /_admin/apps/dc-kinds/scopes/reno/components/sampling
    And the request is executed
    And a 2nd ordered GET request to /dc-kinds/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61' for 2nd ordered request
    When the floor command is run with 'work dc-kinds devon --quantity 2'
    And the helper command is run with 'until /_admin/apps/dc-kinds/scopes/reno/components/sampling error.code=NOT_FOUND --within 20'
    And the 2nd ordered request is executed
    Then the response payload properties are:
      | status | draining |
    And the floor command's output has the following properties:
      | kind  | check |
      | right | true  |
    And the response payload properties for 2nd ordered response are:
      | state | ready |

  @compilers
  Scenario: A carton that was packed wrong is found before it leaves, and is packed again
    Given the floor command is run with 'open dc-wrong --goods mug'
    And the appd command is run with 'publish examples/distribution/extensions/sampling'
    And the appd command is run with 'install dc-wrong reno sampling@1.0.0 --config {"share":100}'
    And the floor command is run with 'ship dc-wrong S-1 mug=2'
    And the floor command is run with 'work dc-wrong devon --times 2'
    And a GET request to /dc-wrong/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61'
    And a 2nd ordered GET request to /dc-wrong/reno/issues
    And the request header authorization is 'Bearer key-dc-6180' for 2nd ordered request
    When the floor command is run with 'work dc-wrong devon --quantity 1'
    And the request is executed
    And the 2nd ordered request is executed
    Then the floor command's output has the following properties:
      | kind  | check |
      | right | false |
    And the response payload properties are:
      | state | packing |
    And the response payload properties for 2nd ordered response are:
      | issues[0].team | Outbound                                                      |
      | issues[0].what | C-1001 for S-1 held 1 × Stoneware Mug where there should be 2 |

  Scenario: Two centers run the same thing and see nothing of each other
    Given the floor command is run with 'open dc-two --goods mug'
    And a GET request to /dc-two/columbus/stock/mug
    And the request header authorization is 'Bearer key-dc-1618'
    And a 2nd ordered GET request to /dc-two/columbus/stock/mug
    And the request header authorization is 'Bearer key-dc-3141' for 2nd ordered request
    And a 3rd ordered GET request to /dc-two/reno/stock/mug
    And the request header authorization is 'Bearer key-dc-1618' for 3rd ordered request
    When the request is executed
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties are:
      | total | 0 |
    And the 2nd ordered response status code is 401
    And the 3rd ordered response status code is 401

  Scenario: The office has one screen, made of what each team put on it
    Given the floor command is run with 'open dc-office --goods mug'
    And the floor command is run with 'ship dc-office S-1 mug=2'
    And a GET request to /dc-office/reno/office
    And the request header authorization is 'Bearer key-dc-5772'
    When the request is executed
    Then the response payload properties are:
      | screen.title                       | Today                   |
      | panels[0].from                     | reno/assurance-ui       |
      | panels[1].from                     | reno/shipments-overview |
      | panels[1].blocks[0].items[0].title | S-1 to Mission Street   |
      | panels[2].from                     | reno/trucks-ui          |
      | panels[3].from                     | reno/work-overview      |
