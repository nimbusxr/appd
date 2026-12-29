Feature: What is embedded where can be asked
  An application runs at the origin, all of it. Parts of it are embedded: they also run on
  nodes, so that they go on answering when the origin cannot be reached. A component's team
  says whether it may be embedded: on any node, or only where something holds, which it names
  and a component of the application answers (conditions.feature). An application says nothing
  to have that, a word to hold a component back, and a condition to hold it back in part. A
  node says what it calls itself when it asks, and appd works out the rest from its key: appd
  knows who a node is and never what it is or where. What all of that comes to is asked in one
  place: where each component is embedded, the nodes that are known, what a node holds, and
  what it cannot do while it is cut off. None of this is about shops: the application here is a
  noticeboard, and a help desk. "house-device" is its own name for a node of the operator's.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |

  Scenario: A component is embedded where its team says, and the composition says nothing
    Given a PUT request to /_admin/apps/embeds-team/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.house-device.artifact | registered-device@1.0.0 |
      | scopes.main.components.board.artifact        | roaming-board@1.0.0     |
      | scopes.main.components.weather.artifact      | roaming-pinner@1.0.0    |
      | scopes.main.components.gazette.artifact      | pinner@1.0.0            |
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/embeds-team/embeds
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | enrolled.nodes                            | []                                                                     |
      | enrolled.holds[0].nodes                   | []                                                                     |
      | enrolled.holds[0].scopes                  | ["main"]                                                               |
      | enrolled.holds[0].parts.main.board        | {"artifact":"roaming-board@1.0.0","may":true,"embed":true,"here":true} |
      | enrolled.holds[0].parts.main.weather.here | true                                                                   |
      | enrolled.holds[0].parts.main.gazette.here | false                                                                  |
      | enrolled.holds[0].parts.main.gazette.why  | its team does not say it may be embedded                               |
      | own.holds.scopes                          | null                                                                   |
      | own.holds.parts.main.board.here           | true                                                                   |
      | enrolled.holds[0].holds                   | ["house-device"]                                                       |
      | own.holds.holds                           | []                                                                     |
      | own.holds.parts.main.weather.may          | {"when":["house-device"]}                                              |
      | own.holds.parts.main.weather.here         | false                                                                  |
      | own.holds.parts.main.weather.why          | it is embedded only where "house-device" holds                         |
      | own.holds.parts.main.gazette.why          | its team does not say it may be embedded                               |

  Scenario: A composition holds a component back from where its team says it may be embedded
    Given a PUT request to /_admin/apps/embeds-held/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.house-device.artifact | registered-device@1.0.0 |
      | scopes.main.components.board.artifact        | roaming-board@1.0.0     |
      | scopes.main.components.board.embed.when      | ["house-device"]        |
      | scopes.main.components.weather.artifact      | roaming-pinner@1.0.0    |
      | scopes.main.components.weather.embed         | false                   |
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/embeds-held/embeds
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | enrolled.holds[0].parts.main.board.here    | true                                           |
      | own.holds.parts.main.board.may             | true                                           |
      | own.holds.parts.main.board.embed           | {"when":["house-device"]}                      |
      | own.holds.parts.main.board.here            | false                                          |
      | own.holds.parts.main.board.why             | it is embedded only where "house-device" holds |
      | enrolled.holds[0].parts.main.weather.may   | {"when":["house-device"]}                      |
      | enrolled.holds[0].parts.main.weather.embed | undefined                                      |
      | enrolled.holds[0].parts.main.weather.here  | false                                          |
      | enrolled.holds[0].parts.main.weather.why   | the composition holds it back                  |

  Scenario: A component whose configuration names a secret is embedded on no node, and that is said
    Given a PUT request to /_admin/secrets/embeds-secret/board-key
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | value | sk_test_embeds_secret_41c7 |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/embeds-secret/composition
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | scopes.main.components.board.artifact           | roaming-board@1.0.0     |
      | scopes.main.components.board.config.key.$secret | embeds-secret/board-key |
    And the 2nd ordered request is executed
    And a 3rd ordered GET request to /_admin/apps/embeds-secret/embeds
    When the 3rd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 3rd ordered response are:
      | own.holds.parts.main.board.may          | true                                                                   |
      | own.holds.parts.main.board.embed        | undefined                                                              |
      | own.holds.parts.main.board.here         | false                                                                  |
      | own.holds.parts.main.board.why          | its configuration names a secret, and a secret never leaves the origin |
      | enrolled.holds[0].parts.main.board.here | false                                                                  |

  Scenario: A node answers by itself what runs on it, keeps what is marked to wait, and refuses the rest
    Given a PUT request to /_admin/apps/embeds-addresses/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.house-device.artifact | registered-device@1.0.0 |
      | scopes.main.components.board.artifact        | roaming-board@1.0.0     |
      | scopes.main.components.board.embed.when      | ["house-device"]        |
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/embeds-addresses/embeds
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | enrolled.holds[0].addresses | {"alone":2,"kept":1,"refused":0} |
      | own.holds.addresses         | {"alone":0,"kept":1,"refused":2} |

  Scenario: What runs on a node and needs something that does not is said before the node is cut off
    Given a PUT request to /_admin/apps/embeds-without/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.house-device.artifact | registered-device@1.0.0 |
      | scopes.main.components.board.artifact        | noticeboard@1.0.0       |
      | scopes.main.components.weather.artifact      | roaming-pinner@1.0.0    |
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/embeds-without/embeds
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | enrolled.holds[0].parts.main.weather.here | true                                                                   |
      | enrolled.holds[0].parts.main.board.here   | false                                                                  |
      | enrolled.holds[0].without[0].scope        | main                                                                   |
      | enrolled.holds[0].without[0].component    | weather                                                                |
      | enrolled.holds[0].without[0].why          | main/board does not run here: its team does not say it may be embedded |
      | enrolled.holds[0].without[1]              | undefined                                                              |
    And the response payload property enrolled.holds[0].without[0].what matches "board" for 2nd ordered response

  Scenario: A kind of record a node is given no copy of is said for the component that keeps it
    Given a PUT request to /_admin/apps/embeds-records/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.house-device.artifact | registered-device@1.0.0 |
      | scopes.main.components.steps.artifact        | roaming-steps@1.0.0     |
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/embeds-records/embeds
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | enrolled.holds[0].parts.main.steps.here | true                                                        |
      | enrolled.holds[0].without[0].component  | steps                                                       |
      | enrolled.holds[0].without[0].what       | its "log"                                                   |
      | enrolled.holds[0].without[0].why        | its team gives no node a copy of it                         |
      | enrolled.holds[0].without[1]            | undefined                                                   |
      | own.holds.parts.main.steps.here         | true                                                        |
      | own.holds.without[0].what               | its "log"                                                   |
      | own.holds.without[1].what               | its "tally"                                                 |
      | own.holds.without[1].why                | its team gives a copy of it only where "house-device" holds |
      | own.holds.without[2]                    | undefined                                                   |

  Scenario: What a component that does not run on a node has to answer for there is left out, and what it only said stays
    Given a PUT request to /_admin/apps/embeds-left-out/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.greeter.artifact        | greeter@1.0.0                                                     |
      | scopes.main.components.company-device.artifact | registered-device@1.0.0                                           |
      | scopes.main.components.desk.artifact           | shell@1.0.0                                                       |
      | scopes.main.components.placard.artifact        | placard@1.0.0                                                     |
      | scopes.main.components.placard.config.screens  | [{"at":"ticket/:id","title":"Ticket"}]                            |
      | scopes.main.components.placard.config.panels   | [{"id":"ticket","screen":"ticket","slot":"main","says":"Ticket"}] |
    And the request is executed
    And a 2nd ordered GET request to /_admin/apps/embeds-left-out/embeds
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | enrolled.holds[0].parts.main.desk.here    | true                                     |
      | enrolled.holds[0].parts.main.placard.here | false                                    |
      | enrolled.holds[0].without[0].component    | greeter                                  |
      | enrolled.holds[0].without[0].what         | its "asked"                              |
      | enrolled.holds[0].without[1].component    | greeter                                  |
      | enrolled.holds[0].without[1].what         | its "guest"                              |
      | enrolled.holds[0].without[2]              | undefined                                |
      | enrolled.holds[0].leftOut[0].component    | placard                                  |
      | enrolled.holds[0].leftOut[0].what         | on "desk.ui": panel "ticket"             |
      | enrolled.holds[0].leftOut[0].why          | its team does not say it may be embedded |
      | enrolled.holds[0].leftOut[1]              | undefined                                |

  Scenario: An enrolled node holds the scopes it was enrolled for, and nothing of another
    Given a PUT request to /_admin/apps/embeds-scopes/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.shared.components.board.artifact        | roaming-board@1.0.0      |
      | scopes.shared.components.house-device.artifact | registered-device@1.0.0  |
      | scopes.floor.imports.shared                    | ["board","house-device"] |
      | scopes.floor.components.weather.artifact       | roaming-pinner@1.0.0     |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/embeds-scopes/nodes/back-room
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | key    | key-of-embeds-scopes-back-room |
      | scopes | ["floor", "shared"]            |
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/embeds-scopes/nodes/counter
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | key    | key-of-embeds-scopes-counter |
      | scopes | ["floor"]                    |
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /_admin/apps/embeds-scopes/embeds
    When the 4th ordered request is executed
    Then the response payload properties for 4th ordered response are:
      | enrolled.nodes[0].name                    | back-room                                                        |
      | enrolled.nodes[0].scopes                  | ["floor","shared"]                                               |
      | enrolled.nodes[0].asked                   | null                                                             |
      | enrolled.nodes[1].name                    | counter                                                          |
      | enrolled.holds[0].nodes                   | ["back-room"]                                                    |
      | enrolled.holds[0].without                 | []                                                               |
      | enrolled.holds[1].nodes                   | ["counter"]                                                      |
      | enrolled.holds[1].scopes                  | ["floor"]                                                        |
      | enrolled.holds[1].parts.shared.board.here | false                                                            |
      | enrolled.holds[1].parts.shared.board.why  | this node does not hold "shared"                                 |
      | enrolled.holds[1].without[0].component    | weather                                                          |
      | enrolled.holds[1].without[0].why          | shared/board does not run here: this node does not hold "shared" |

  Scenario: A node says what it calls itself when it asks, and is listed by that
    Given a PUT request to /_admin/apps/embeds-asked/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact | roaming-board@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/embeds-asked-box on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | embeds-asked    |
      | scopes | ["main"]        |
      | says   | Back office 2.1 |
    And the request is executed on edge
    And the appd command is run with 'enrol embeds-asked embeds-asked-box --node http://127.0.0.1:8790 --scopes main'
    And a 2nd ordered POST request to /_edge/nodes/embeds-asked-box/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/embeds-asked-box/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered PUT request to /_edge/nodes/embeds-asked-phone on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | origin | ${sys:host.url}         |
      | app    | embeds-asked            |
      | says   | Noticeboard for iOS 3.0 |
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/embeds-asked-phone/sync on edge
    And the 5th ordered request is executed on edge
    When the appd command is run with 'embeds embeds-asked'
    Then the appd command's output has a line matching "^  embeds-asked-box +main +Back office 2\.1 +asked \d+ s ago +has composition \d+$"
    And the appd command's output has a line matching "^  Noticeboard for iOS 3\.0 +\d+ nodes? asked in the last thirty days"
    And the appd command's output contains "embedded on any node: 1"
    And the appd command's output contains "runs      1 of 1 component: main 1 of 1"
    And the appd command's output contains "answers 2 of 3 addresses by itself, keeps 1 to send later, refuses 0"

  Scenario: A screen on a node that is cut off names the panels it is without
    Given a PUT request to /_admin/apps/embeds-away/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                         |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                            |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                          |
      | scopes.main.components.placard.config.screens | [{"at":"ticket/:id","title":"Ticket"}]                                 |
      | scopes.main.components.placard.config.panels  | [{"id":"ticket","screen":"ticket","slot":"main","says":"Ticket {id}"}] |
    And the request is executed
    And a PUT request to /_edge/nodes/embeds-away on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | embeds-away     |
    And the request is executed on edge
    And a 2nd ordered GET request to /@embeds-away/embeds-away/main/desk/ticket/T-7 on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/embeds-away/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered GET request to /@embeds-away/embeds-away/main/desk/ticket/T-7 on edge
    When the 4th ordered request is executed on edge
    Then the response payload property screen.away is undefined for 2nd ordered response on edge
    And the response payload properties for 4th ordered response on edge are:
      | screen.title | Ticket                  |
      | screen.away  | ["main/placard#ticket"] |
      | panels       | []                      |
