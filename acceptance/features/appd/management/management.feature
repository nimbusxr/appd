Feature: A host is managed by whoever holds a key it was told of, and by nobody else
  What is released, configured and removed in an application is asked at the management API. It
  has a port of its own, away from where people use the application. Whoever asks signs each
  request with a key: an operator's, which the host was started with, or a team's, which an
  application's operator trusts. An operator may ask anything. A team releases its own
  components, and reaches no further. appd knows keys, and nobody's name or rank. What was asked
  is written down with what came of it.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the public service with the following properties:
      | url | ${sys:host.url} |
    And the management service with the following properties:
      | url | ${sys:manage.url} |
    And the manager command with the following properties:
      | command | mise exec -- node acceptance/scenes/managing.mjs |
      | dir     | ..                                               |
      | timeout | 3m                                               |

  @asvs:13.2.1
  Scenario: Whoever has no key is told nothing
    Given a GET request to /_admin/artifacts on management
    When the request is executed on management
    Then the response status code is 401 on management
    And the response payload properties for response on management are:
      | error.code | NOT_SIGNED |
      | artifacts  | undefined  |

  Scenario: Where people use the applications there is no management API, key or no key
    Given a GET request to /_admin/artifacts on public
    When the request is executed on public
    Then the response status code is 404 on public
    And the response payload properties for response on public are:
      | error.code    | NOT_FOUND                                                |
      | error.message | the management API is not here: it has a port of its own |

  @asvs:13.2.1
  Scenario: A key the host was not told of opens nothing
    Given the manager command is run with 'open lock-stranger'
    When the manager command is run with 'look lock-stranger stranger'
    Then the manager command's output has the following properties:
      | status | 401         |
      | code   | UNKNOWN_KEY |

  Scenario: A host that was told of no key is managed by nobody
    When the manager command is run with 'keyless'
    Then the manager command's output has the following properties:
      | status | 401    |
      | code   | LOCKED |

  @asvs:4.1.5
  Scenario: What was changed after it was signed is not done
    Given the manager command is run with 'open lock-altered'
    And a GET request to /_admin/apps/lock-altered/scopes/main/components/door
    When the manager command is run with 'change lock-altered operator door {"config":{"allow":["robin"]}} --altered'
    And the request is executed
    Then the manager command's output has the following properties:
      | status | 401           |
      | code   | BAD_SIGNATURE |
    And the response payload property config is null

  @asvs:4.1.5
  Scenario: What somebody overheard is not done a second time
    Given the manager command is run with 'open lock-again'
    When the manager command is run with 'secret lock-again operator first --again'
    Then the manager command's output has the following properties:
      | status | 401          |
      | code   | ASKED_BEFORE |

  @asvs:4.1.5
  Scenario: A signature is good for a minute
    Given the manager command is run with 'open lock-late'
    When the manager command is run with 'look lock-late operator --late 90'
    Then the manager command's output has the following properties:
      | status | 401   |
      | code   | STALE |

  @asvs:13.2.1
  Scenario: What cannot sign carries a token made with a key
    Given the manager command is run with 'open lock-token'
    When the manager command is run with 'compose lock-token operator --token all'
    Then the manager command's output has the following properties:
      | status | 200  |
      | code   | null |

  @asvs:9.2.1
  Scenario: A token is over when it says it is
    Given the manager command is run with 'open lock-over'
    When the manager command is run with 'look lock-over operator --token all --minutes 15 --ago 20'
    Then the manager command's output has the following properties:
      | status | 401   |
      | code   | STALE |

  @asvs:9.2.1
  Scenario: A token made for longer than an hour is not accepted at all
    Given the manager command is run with 'open lock-long'
    When the manager command is run with 'look lock-long operator --token all --minutes 90'
    Then the manager command's output has the following properties:
      | status | 401       |
      | code   | BAD_TOKEN |

  @asvs:9.1.1
  Scenario: A token somebody made with a key of their own is not accepted
    Given the manager command is run with 'open lock-forged'
    When the manager command is run with 'look lock-forged stranger --token all'
    Then the manager command's output has the following properties:
      | status | 401         |
      | code   | UNKNOWN_KEY |

  @asvs:13.2.2
  Scenario: A token made only for looking changes nothing
    Given the manager command is run with 'open lock-look'
    When the manager command is run with 'compose lock-look operator --token look'
    Then the manager command's output has the following properties:
      | status  | 403                            |
      | code    | FORBIDDEN                      |
      | message | this token is only for looking |

  @asvs:13.2.2
  Scenario: A token made for one application is of no use for another
    Given the manager command is run with 'open lock-other'
    When the manager command is run with 'look lock-other operator --token lock-elsewhere'
    Then the manager command's output has the following properties:
      | status  | 403                                     |
      | message | this token is only for "lock-elsewhere" |

  @asvs:8.2.1
  Scenario: A team releases its own component without an operator
    Given the manager command is run with 'open lock-release'
    And a GET request to /_admin/apps/lock-release/scopes/main/components/notes
    When the manager command is run with 'release lock-release notes notes 1.1.0'
    And the request is executed
    Then the manager command's output has the following properties:
      | status | 200  |
      | code   | null |
    And the response payload property artifact is "lock-release-notes@1.1.0"

  @asvs:8.2.1
  Scenario: A team changes nothing about another team's component
    Given the manager command is run with 'open lock-theirs'
    And a GET request to /_admin/apps/lock-theirs/scopes/main/components/door
    When the manager command is run with 'change lock-theirs notes door {"config":{"allow":["robin"]}}'
    And the request is executed
    Then the manager command's output has the following properties:
      | status  | 403                                               |
      | code    | FORBIDDEN                                         |
      | message | lock-theirs-door@1.0.0 is not signed by this team |
    And the response payload property config is null

  @asvs:8.2.1
  Scenario: A team does not remove another team's component
    Given the manager command is run with 'open lock-remove'
    And a GET request to /_admin/apps/lock-remove/scopes/main/components/door
    When the manager command is run with 'remove lock-remove notes door'
    And the request is executed
    Then the manager command's output has the following properties:
      | status | 403       |
      | code   | FORBIDDEN |
    And the response payload property status is "active"

  @asvs:8.2.1
  Scenario: A team does not force its component out from under whoever uses it
    Given the manager command is run with 'open lock-force'
    And a GET request to /_admin/apps/lock-force/scopes/main/components/notes
    When the manager command is run with 'remove lock-force notes notes?%66orce=true'
    And the request is executed
    Then the manager command's output has the following properties:
      | status | 403       |
      | code   | FORBIDDEN |
    And the response payload property status is "active"

  @asvs:8.2.1
  Scenario: A team does not put a version of its own beside another team's component
    Given the manager command is run with 'open lock-beside'
    When the manager command is run with 'offer lock-beside notes door lock-beside-copy@1.0.0'
    Then the manager command's output has the following properties:
      | status | 403       |
      | code   | FORBIDDEN |

  @asvs:8.2.1
  Scenario: A team adds only what it signed itself
    Given the manager command is run with 'open lock-add'
    When the manager command is run with 'add lock-add notes gate lock-add-gate@1.0.0'
    Then the manager command's output has the following properties:
      | status | 403       |
      | code   | FORBIDDEN |

  @asvs:8.2.1
  Scenario: A team does not publish under a name that is another team's
    Given the manager command is run with 'open lock-name'
    When the manager command is run with 'release lock-name notes door 1.1.0'
    Then the manager command's output has the following properties:
      | status  | 403                                                                                                   |
      | message | the latest "lock-name-door" is not signed by this team: an operator can publish the first one that is |

  @asvs:13.2.2
  Scenario: A team does not give its component a secret it did not have
    Given the manager command is run with 'open lock-secret'
    When the manager command is run with 'change lock-secret notes notes {"config":{"key":{"$secret":"payments/provider-key"}}}'
    Then the manager command's output has the following properties:
      | status  | 403                                                                                                                      |
      | message | this would give the component the secret "payments/provider-key", which it does not have: that is for an operator to say |

  @asvs:13.2.2
  Scenario: A team does not say where its component may be embedded in spite of the operator
    Given the manager command is run with 'open lock-embed'
    And the manager command is run with 'change lock-embed operator notes {"embed":false}'
    When the manager command is run with 'change lock-embed notes notes {"embed":true}'
    Then the manager command's output has the following properties:
      | status | 403       |
      | code   | FORBIDDEN |

  @asvs:8.2.1
  @asvs:15.2.2
  Scenario: A team does not give its component more of the machine than the operator did
    Given the manager command is run with 'open lock-limits'
    When the manager command is run with 'change lock-limits notes notes {"limits":{"steps":100000}}'
    Then the manager command's output has the following properties:
      | status | 403       |
      | code   | FORBIDDEN |

  @asvs:8.2.1
  Scenario: A team has what its own component refused carried out again, and is not told what was asked
    Given the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the manager command is run with 'open lock-claim'
    And the helper command is run with 'replay lock-claim main POST /steps --key acceptance/keys/stranger.json --id 7b1e94c2-0f5d-4a68-93ce-d1a2b3c4e503 --body {"refuse":true}'
    When the manager command is run with 'again lock-claim doors 7b1e94c2-0f5d-4a68-93ce-d1a2b3c4e503'
    Then the manager command's output has the following properties:
      | status         | 200                                               |
      | body.component | main/door                                         |
      | body.state     | refused                                           |
      | body.reason    | asked to refuse, after the first step was counted |
      | body.path      | undefined                                         |
      | body.body      | undefined                                         |

  @asvs:8.2.1
  Scenario: A team has nothing carried out again that was asked of another team's component
    Given the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the manager command is run with 'open lock-claims'
    And the helper command is run with 'replay lock-claims main POST /steps --key acceptance/keys/stranger.json --id c84d0b7a-61e2-4f39-8a15-0e9f7d6c5b04 --body {"refuse":true}'
    When the manager command is run with 'again lock-claims notes c84d0b7a-61e2-4f39-8a15-0e9f7d6c5b04'
    Then the manager command's output has the following properties:
      | status  | 403                                                       |
      | code    | FORBIDDEN                                                 |
      | message | this was asked of a component that this team did not sign |

  @asvs:8.2.1
  Scenario: The composition as a whole is an operator's
    Given the manager command is run with 'open lock-compose'
    When the manager command is run with 'compose lock-compose notes'
    Then the manager command's output has the following properties:
      | status  | 403                                                                                  |
      | message | this is an operator's to do: the team "notes" releases its own components, and looks |

  @asvs:16.2.1 @asvs:16.3.2
  Scenario: What was asked is written down with whose key it was and what came of it
    Given the manager command is run with 'open lock-asked'
    And the manager command is run with 'release lock-asked notes notes 1.1.0'
    And the manager command is run with 'remove lock-asked doors notes'
    And a GET request to /_admin/apps/lock-asked/asked
    When the request is executed
    Then the response status code is 200
    And the response payload properties are:
      | asked[0].who    | operator                                             |
      | asked[0].team   | false                                                |
      | asked[0].path   | /_admin/apps/lock-asked/trust                        |
      | asked[2].who    | notes                                                |
      | asked[2].team   | true                                                 |
      | asked[2].method | PATCH                                                |
      | asked[2].path   | /_admin/apps/lock-asked/scopes/main/components/notes |
      | asked[2].what   | lock-asked-notes@1.1.0                               |
      | asked[2].status | 200                                                  |
      | asked[3].who    | doors                                                |
      | asked[3].method | DELETE                                               |
      | asked[3].status | 403                                                  |
      | asked[3].code   | FORBIDDEN                                            |

  @asvs:16.2.5
  Scenario: A secret is not written down with who set it
    Given the manager command is run with 'open lock-quiet'
    And the manager command is run with 'secret lock-quiet operator nobody-reads-this-4471'
    When the manager command is run with 'written lock-quiet operator nobody-reads-this-4471'
    Then the manager command's output has the following properties:
      | path      | /_admin/secrets/lock-quiet/one |
      | who       | operator                       |
      | status    | 200                            |
      | mentioned | false                          |
