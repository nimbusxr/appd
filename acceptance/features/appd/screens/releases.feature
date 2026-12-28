Feature: A screen can say which release each of its parts is from
  A screen is made of parts that several components put there. One of these may run in two releases at once:
  the one that most people have, and the next, which some are given early. A shell says of every part which
  component and which team it is from. Where its configuration says "releases": true, it says as well which
  release of that component it is, by name and version, and each person is told of the one they are given.
  No shell does so by itself: whoever only uses an application has nothing to do with its releases.
  Here placard puts on the desk when it is open, in 1.0.0 and in 1.1.0 with the same words.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |

  Scenario: Whoever is given a release early is told that it is that one, and everybody else is told of theirs
    Given a PUT request to /_admin/apps/releases-early/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact                           | shell@1.0.0                                                        |
      | scopes.main.components.desk.config.releases                    | true                                                               |
      | scopes.main.components.placard.artifact                        | placard@1.0.0                                                      |
      | scopes.main.components.placard.config.screens                  | [{"at":"home","title":"Desk"}]                                     |
      | scopes.main.components.placard.config.panels                   | [{"id":"hours","screen":"home","slot":"main","says":"Open today"}] |
      | scopes.main.components.placard.config.ways                     | [{"id":"desk","label":"Desk","to":"home"}]                         |
      | scopes.main.components.placard.variants.next.artifact          | placard@1.1.0                                                      |
      | scopes.main.components.placard.variants.next.config.screens    | [{"at":"home","title":"Desk"}]                                     |
      | scopes.main.components.placard.variants.next.config.panels     | [{"id":"hours","screen":"home","slot":"main","says":"Open today"}] |
      | scopes.main.components.placard.variants.next.config.ways       | [{"id":"desk","label":"Desk","to":"home"}]                         |
      | scopes.main.components.placard.variants.next.audience.subjects | ["ada"]                                                            |
      | scopes.main.components.guest.artifact                          | guest@1.0.0                                                        |
      | scopes.main.components.guest.config.panels                     | [{"id":"bell","screen":"home","slot":"side","says":"Ring twice"}]  |
    And the request is executed
    And a 2nd ordered GET request to /releases-early/main/desk
    And the request header x-subject is "ada" for 2nd ordered request
    And a 3rd ordered GET request to /releases-early/main/desk
    And the request header x-subject is "bob" for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | screen.release.name       | placard    |
      | screen.release.version    | 1.1.0      |
      | nav[0].release.version    | 1.1.0      |
      | panels[0].id              | hours      |
      | panels[0].blocks[0].text  | Open today |
      | panels[0].release.name    | placard    |
      | panels[0].release.version | 1.1.0      |
      | panels[1].id              | bell       |
      | panels[1].release.name    | guest      |
      | panels[1].release.version | 1.0.0      |
    And the response payload properties for 3rd ordered response are:
      | screen.release.version    | 1.0.0      |
      | nav[0].release.version    | 1.0.0      |
      | panels[0].blocks[0].text  | Open today |
      | panels[0].release.name    | placard    |
      | panels[0].release.version | 1.0.0      |
      | panels[1].release.version | 1.0.0      |

  Scenario: What somebody has on their screen is sent again when it is from the next release, though it says the same
    Given a PUT request to /_admin/apps/releases-same/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                        |
      | scopes.main.components.desk.config.releases   | true                                                               |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                      |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Desk"}]                                     |
      | scopes.main.components.placard.config.panels  | [{"id":"hours","screen":"home","slot":"main","says":"Open today"}] |
    And the request is executed
    When the helper command is run with 'send acceptance/features/appd/screens/next-release.json'
    Then the helper command's output has the following properties:
      | opened.body.panels[0].release.version | 1.0.0      |
      | opened.body.panels[0].blocks[0].text  | Open today |
      | before.body.panels[0].same            | true       |
      | before.body.panels[0].blocks          | undefined  |
      | released.status                       | 200        |
      | after.body.panels[0].same             | undefined  |
      | after.body.panels[0].release.version  | 1.1.0      |
      | after.body.panels[0].blocks[0].text   | Open today |

  Scenario: A shell that is not told to says nothing of releases
    Given a PUT request to /_admin/apps/releases-unsaid/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                        |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                      |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Desk"}]                                     |
      | scopes.main.components.placard.config.panels  | [{"id":"hours","screen":"home","slot":"main","says":"Open today"}] |
      | scopes.main.components.placard.config.ways    | [{"id":"desk","label":"Desk","to":"home"}]                         |
    And the request is executed
    And a 2nd ordered GET request to /releases-unsaid/main/desk
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | screen.from       | main/placard |
      | screen.release    | undefined    |
      | nav[0].from       | main/placard |
      | nav[0].release    | undefined    |
      | panels[0].from    | main/placard |
      | panels[0].release | undefined    |
