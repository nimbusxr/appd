Feature: A component runs because a record changed
  Often something has to happen after a change that nobody should wait for, and that nobody will come
  back to ask about: the next step of a job, a letter, a list that has to agree. So a component may say
  in its manifest what of it is run after a record of a kind was changed. The host sees to it at the
  origin: at least once after every change, one run at a time for each record, and again until it
  succeeds, whatever dies meanwhile. A run sees all that was changed before it began, and what it
  changes in that same record is followed by no other.

  Here it is a row of dominoes. Somebody tips the first, and that is all they do.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |
    And the outage command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |

  Scenario: One change goes through the whole row, with nobody asking
    Given a PUT request to /_admin/apps/after-row/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /after-row/main/rows/a/tip
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of | 5 |
    When the 2nd ordered request is executed
    And the helper command is run with 'until /after-row/main/rows/a fell=5 --steady 2'
    Then the helper command's output has the following properties:
      | domino[1].runs | 1    |
      | domino[2].runs | 1    |
      | domino[5].runs | 1    |
      | domino[6].runs | null |

  Scenario: However much is changed while it runs is followed by one more run
    Given a PUT request to /_admin/apps/after-more/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /after-more/main/rows/a/tip
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of    | 1 |
      | until | 3 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /after-more/main/rows/a domino.1.runs=1'
    And a 3rd ordered POST request to /after-more/main/rows/a/tip
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | of | 1 |
    And a 4th ordered POST request to /after-more/main/rows/a/tip
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | of | 1 |
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the helper command is run with 'until /after-more/main/rows/a domino.1.runs>1 --steady 2'
    Then the helper command's output has the following properties:
      | domino[1].pushed | 3 |
      | domino[1].runs   | 2 |

  Scenario: However many records change in one moment, each of them is followed by its run
    Given a PUT request to /_admin/apps/after-many/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /after-many/main/rows/a/tip
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | all | 100 |
      | ms  | 500 |
    When the 2nd ordered request is executed
    And the helper command is run with 'until /after-many/main/rows/a?of=100 fell=100'
    Then the helper command's output has the following properties:
      | fell | 100 |

  Scenario: A run that fails is run again until it succeeds
    Given a PUT request to /_admin/apps/after-stuck/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /after-stuck/main/rows/a/tip
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of     | 3 |
      | at     | 2 |
      | sticks | 2 |
    When the 2nd ordered request is executed
    And the helper command is run with 'until /after-stuck/main/rows/a fell=3 --within 30'
    Then the helper command's output has the following properties:
      | domino[1].runs | 1 |
      | domino[2].runs | 3 |
      | domino[3].runs | 1 |

  Scenario: A run that has to look again later asks for it
    Given a PUT request to /_admin/apps/after-later/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /after-later/main/rows/a/tip
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of    | 3 |
      | at    | 2 |
      | leans | 2 |
    When the 2nd ordered request is executed
    And the helper command is run with 'until /after-later/main/rows/a fell=3 --within 30'
    Then the helper command's output has the following properties:
      | domino[2].runs | 2 |
      | domino[3].runs | 1 |

  Scenario: A change does not wait for that
    Given a PUT request to /_admin/apps/after-sooner/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /after-sooner/main/rows/a/tip
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of    | 3    |
      | at    | 2    |
      | leans | 3600 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /after-sooner/main/rows/a domino.2.runs=1 --steady 2'
    And a 3rd ordered POST request to /after-sooner/main/rows/a/tip
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | of   | 3 |
      | from | 2 |
    When the 3rd ordered request is executed
    And the helper command is run with 'until /after-sooner/main/rows/a fell=3'
    Then the helper command's output has the following properties:
      | domino[2].runs | 2 |
      | domino[3].runs | 1 |

  Scenario: That a record was emptied is followed by a run as well
    Given a PUT request to /_admin/apps/after-gone/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /after-gone/main/rows/a/tip
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of | 1 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /after-gone/main/rows/a fell=1'
    And a 3rd ordered POST request to /after-gone/main/rows/a/clear
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | n | 1 |
    When the 3rd ordered request is executed
    # (Where there is no domino any more, it says so in the place before the first.)
    And the helper command is run with 'until /after-gone/main/rows/a domino.0.pushed=1'
    Then the helper command's output has the following properties:
      | domino[1].pushed | null |

  Scenario: Another version does what the one before could not
    Given a PUT request to /_admin/apps/after-newer/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /after-newer/main/rows/a/tip
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | of     | 3    |
      | at     | 2    |
      | sticks | 1000 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /after-newer/main/rows/a domino.2.runs>1'
    And a 3rd ordered PUT request to /_admin/apps/after-newer/scopes/main/components/dominoes
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact | dominoes@2.0.0 |
    When the 3rd ordered request is executed
    And the helper command is run with 'until /after-newer/main/rows/a fell=3 --within 30'
    Then the helper command's output has the following properties:
      | domino[1].by | dominoes@1.0.0 |
      | domino[2].by | dominoes@2.0.0 |
      | domino[3].by | dominoes@2.0.0 |

  Scenario: Nobody outside can have it run
    Given a PUT request to /_admin/apps/after-closed/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /after-closed/_after/main/domino/a%2F1/1
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 404
    And the response payload property error.code is 'NO_ROUTE' for 2nd ordered response

  @isolated
  Scenario: The host dies in the middle, and all that was still to be done is done
    Given the own-cloud command is run with "after-died"
    And a PUT request to /_admin/apps/after-died/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    When the outage command is run with 'interrupt acceptance/features/appd/after/interrupt-died.json --then /after-died/main/rows/a:fell=2'
    And the helper command is run with 'until /after-died/main/rows/a fell=6 --within 90 --steady 2'
    Then the outage command's output has the following properties:
      | interrupted.status | 201  |
      | killed             | true |
      | restarted          | true |
    And the helper command's output has the following properties:
      | domino[1].runs | 1    |
      | domino[2].runs | 1    |
      | domino[3].runs | 1    |
      | domino[6].runs | 1    |
      | domino[7].runs | null |

  @isolated @cloud
  Scenario: A region is lost in the middle, and the other one does the rest
    Given the own-cloud command is run with "after-moved"
    And a PUT request to /_admin/apps/after-moved/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.dominoes.artifact | dominoes@1.0.0 |
    And the request is executed
    When the outage command is run with 'interrupt acceptance/features/appd/after/interrupt-moved.json --instead "lose east" --then /after-moved/main/rows/a:fell=2'
    And the helper command is run with 'until /after-moved/main/rows/a fell=6 --within 90 --steady 2'
    Then the helper command's output has the following properties:
      | domino[1].runs | 1 |
      | domino[2].runs | 1 |
      | domino[6].runs | 1 |
