Feature: A new key that a system does not take stops nobody
  Whoever changes a key can get it wrong: it is mistyped, or it is not valid yet. So the key from before stays where it is as a second one. A
  system is asked with the new key first, and where it says that it does not take that one, with the one before. An operator can also name
  several keys, and they are asked with in the order in which they stand. Nobody who uses the application sees anything of it. The host says in
  its log which key was not taken, by its name.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    # A service that sends texts (models/mappings/texts.json). It takes a key that begins with "known-", says which one it was asked with, and
    # answers any other with a 401.
    And the mocked texts service with the following properties:
      | url | ${sys:models.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 2m                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  Scenario: A key that was mistyped is followed by the one before, and nobody is refused
    Given the appd command is run with 'secret texts-mistyped/key known-before'
    And a POST request to /_admin/apps/texts-mistyped/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                         | lookout@1.0.0                      |
      | config.outside.texts.url         | http://models.localhost:8086/texts |
      | config.outside.texts.key.$secret | texts-mistyped/key                 |
    And the request is executed
    When the helper command is run with 'during /texts-mistyped/main/ask by --body {"system":"texts","path":"/messages","body":{"to":"Ada"}} --do "appd secret texts-mistyped/key nkown-after"'
    Then the helper command's output has the following properties:
      | not[0]           | undefined           |
      | before.status[0] | 201                 |
      | before.status[1] | undefined           |
      | before.by[0]     | Bearer known-before |
      | after.status[0]  | 201                 |
      | after.status[1]  | undefined           |
      | after.by[0]      | Bearer known-before |
      | after.by[1]      | undefined           |

  Scenario: A new key that is taken is the one that is used, though the one before still would be
    Given the appd command is run with 'secret texts-changed/key known-before'
    And a POST request to /_admin/apps/texts-changed/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                         | lookout@1.0.0                      |
      | config.outside.texts.url         | http://models.localhost:8086/texts |
      | config.outside.texts.key.$secret | texts-changed/key                  |
    And the request is executed
    When the helper command is run with 'during /texts-changed/main/ask by --body {"system":"texts","path":"/messages","body":{"to":"Ada"}} --do "appd secret texts-changed/key known-after"'
    Then the helper command's output has the following properties:
      | not[0]          | undefined           |
      | before.by[0]    | Bearer known-before |
      | before.by[1]    | undefined           |
      | after.status[0] | 201                 |
      | after.status[1] | undefined           |
      | after.by[0]     | Bearer known-after  |
      | after.by[1]     | undefined           |

  # The first of them was wrong before too, so it is the next one's turn.
  Scenario: Of several keys the next one is used where the first is taken neither as it is nor as it was
    Given the appd command is run with 'secret texts-several/first known-first'
    And the appd command is run with 'secret texts-several/second known-second'
    And a POST request to /_admin/apps/texts-several/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                 | lookout@1.0.0                                                          |
      | config.outside.texts.url | http://models.localhost:8086/texts                                     |
      | config.outside.texts.key | [{"$secret":"texts-several/first"},{"$secret":"texts-several/second"}] |
    And the request is executed
    When the helper command is run with 'during /texts-several/main/ask by --body {"system":"texts","path":"/messages","body":{"to":"Ada"}} --do "appd secret texts-several/first mistyped; appd secret texts-several/first mistyped-again"'
    Then the helper command's output has the following properties:
      | not[0]          | undefined           |
      | before.by[0]    | Bearer known-first  |
      | before.by[1]    | undefined           |
      | after.status[0] | 201                 |
      | after.status[1] | undefined           |
      | after.by[0]     | Bearer known-second |
      | after.by[1]     | undefined           |

  Scenario: Where no key is taken, whoever asked is told what the system said
    Given the appd command is run with 'secret texts-none/key mistyped'
    And the appd command is run with 'secret texts-none/key mistyped-again'
    And a POST request to /_admin/apps/texts-none/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                         | lookout@1.0.0                      |
      | config.outside.texts.url         | http://models.localhost:8086/texts |
      | config.outside.texts.key.$secret | texts-none/key                     |
    And the request is executed
    And a 2nd ordered POST request to /texts-none/main/http
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | method  | POST      |
      | system  | texts     |
      | path    | /messages |
      | body.to | Ada       |
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | heard.status       | 401                        |
      | heard.body.message | This key is not known here |

  @asvs:13.3.2
  Scenario Outline: <what> is told so at once, and the answer does not repeat it
    Given a POST request to /_admin/apps/<app>/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                     | lookout@1.0.0 |
      | config.outside.texts.<where> | <at>          |
      | config.outside.texts.key     | <keys>        |
    When the request is executed
    Then the response payload properties are:
      | error.message | <message> |

    Examples:
      | what                                                          | app         | where | at                                 | keys                                                                   | message                                                                                                                                                                      |
      | Whoever writes out a key in a list                            | texts-typed | url   | http://models.localhost:8086/texts | ["written-out-1843"]                                                   | the key of "texts" is written out in the composition, where everybody who has the file reads it: keep it with `appd secret <name> <value>`, and say key: { $secret: <name> } |
      | Whoever names several keys for what is no HTTP and has no 401 | texts-line  | tcp   | models.localhost:8086              | [{"$secret":"made-up/another-one"},{"$secret":"made-up/sk_once_long"}] | "texts" in "outside": "key" is a list, and only a system that speaks HTTP is asked again with the next one: say one                                                          |

  @building
  Scenario: A server in a building goes by the next key in its own file, though the building's line is down
    Given the building service with the following properties:
      | url | http://127.0.0.1:8774 |
    And a POST request to /_admin/apps/texts-here/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact             | roaming-lookout@1.0.0 |
      | config.outside.texts | {}                    |
    And the request is executed
    And the appd command is run with 'enrol texts-here default --node http://127.0.0.1:8774 --scopes main --asks texts'
    And a POST request to /_edge/nodes/default/sync on building
    And the request is executed on building
    And a 2nd ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 2nd ordered request on building
    And the request payload properties for 2nd ordered request on building are:
      | up | false |
    And the 2nd ordered request is executed on building
    And a 3rd ordered POST request to /texts-here/main/ask on building
    And a request payload using an application/json empty content template for 3rd ordered request on building
    And the request payload properties for 3rd ordered request on building are:
      | system  | texts     |
      | path    | /messages |
      | body.to | Ada       |
    When the 3rd ordered request is executed on building
    Then the response payload properties for 3rd ordered response on building are:
      | by | Bearer known-on-the-server |
