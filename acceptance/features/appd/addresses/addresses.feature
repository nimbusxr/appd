Feature: An address means the same wherever it is asked
  What somebody asks for is in an address, and an id in it may hold anything: a space, a slash, a
  letter with an accent. An address is taken apart and read once, by the same rule in the cloud
  and on a device that cannot reach it, and whatever goes by it goes by what was read: which
  component answers, and who may ask.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |

  @asvs:1.1.1
  Scenario: A device that is cut off takes an address for what the cloud takes it for
    Given a PUT request to /_admin/apps/address-cut/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact | roaming-board@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/address-cut on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | address-cut     |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/address-cut/link on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | up | false |
    And the 2nd ordered request is executed on edge
    And a 2nd ordered GET request to /address-cut/main/board/caf%C3%A9%20menu/50%25+tax
    And a 3rd ordered GET request to /@address-cut/address-cut/main/board/caf%C3%A9%20menu/50%25+tax on edge
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed on edge
    Then the response payload property under is "café menu/50%+tax" for 2nd ordered response
    And the response payload property under is "café menu/50%+tax" for 3rd ordered response on edge
    And the response header x-appd-offline is '"true"' for 3rd ordered response on edge

  @asvs:1.1.1
  Scenario: Something may be called anything, and what leads to its screen finds it
    Given a PUT request to /_admin/apps/address-names/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                                                                                                           |
      | scopes.main.components.placard.artifact       | roaming-placard@1.0.0                                                                                                                                                                                                 |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Home"},{"at":"ticket/:id","title":"Ticket"}]                                                                                                                                                   |
      | scopes.main.components.placard.config.panels  | [{"id":"latest","screen":"home","slot":"main","says":"Latest","links":[{"label":"Half price","screen":"ticket","with":{"id":"50% off/café?"}}]},{"id":"ticket","screen":"ticket","slot":"main","says":"Ticket {id}"}] |
    And the request is executed
    And a 2nd ordered GET request to /address-names/main/desk
    And a 3rd ordered GET request to /address-names/main/desk/ticket/50%25%20off%2Fcaf%C3%A9%3F
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload property panels[0].blocks[1].link.to is "ticket/50%25%20off%2Fcaf%C3%A9%3F" for 2nd ordered response
    And the response payload properties for 3rd ordered response are:
      | screen.name              | ticket               |
      | screen.params.id         | 50% off/café?        |
      | panels[0].blocks[0].text | Ticket 50% off/café? |

  @asvs:1.1.1
  Scenario: A button about something finds it, whatever it is called
    Given a PUT request to /_admin/apps/address-buttons/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                                                     |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                                                                                                   |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Home"}]                                                                                                                                  |
      | scopes.main.components.placard.config.panels  | [{"id":"latest","screen":"home","slot":"main","says":"Latest","buttons":[{"label":"Take it down","path":"/placards/:id/notes","with":{"id":"50% off/café?"}}]}] |
    And the request is executed
    And a 2nd ordered GET request to /address-buttons/main/desk
    And a 3rd ordered GET request to /address-buttons/main/placards/50%25%20off%2Fcaf%C3%A9%3F/notes
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload property panels[0].blocks[1].action.path is "/placards/50%25%20off%2Fcaf%C3%A9%3F/notes" for 2nd ordered response
    And the response payload property placard is "50% off/café?" for 3rd ordered response

  @asvs:1.1.1
  Scenario: What leads to a screen finds it on a device that is cut off too
    Given a PUT request to /_admin/apps/address-names-cut/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                                                                                                           |
      | scopes.main.components.placard.artifact       | roaming-placard@1.0.0                                                                                                                                                                                                 |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Home"},{"at":"ticket/:id","title":"Ticket"}]                                                                                                                                                   |
      | scopes.main.components.placard.config.panels  | [{"id":"latest","screen":"home","slot":"main","says":"Latest","links":[{"label":"Half price","screen":"ticket","with":{"id":"50% off/café?"}}]},{"id":"ticket","screen":"ticket","slot":"main","says":"Ticket {id}"}] |
    And the request is executed
    And a PUT request to /_edge/nodes/address-names-cut on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}   |
      | app    | address-names-cut |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/address-names-cut/link on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | up | false |
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@address-names-cut/address-names-cut/main/desk on edge
    And a 4th ordered GET request to /@address-names-cut/address-names-cut/main/desk/ticket/50%25%20off%2Fcaf%C3%A9%3F on edge
    When the 3rd ordered request is executed on edge
    And the 4th ordered request is executed on edge
    Then the response payload property panels[0].blocks[1].link.to is "ticket/50%25%20off%2Fcaf%C3%A9%3F" for 3rd ordered response on edge
    And the response payload properties for 4th ordered response on edge are:
      | screen.params.id         | 50% off/café?        |
      | panels[0].blocks[0].text | Ticket 50% off/café? |
    And the response header x-appd-offline is '"true"' for 4th ordered response on edge

  @asvs:1.1.1
  Scenario: An address that cannot be read is refused
    Given a PUT request to /_admin/apps/address-unread/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact | roaming-board@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /address-unread/main/board/%FF
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 400
    And the response payload properties for 2nd ordered response are:
      | error.code    | BAD_REQUEST                 |
      | error.message | this address cannot be read |

  Scenario Outline: A request says in its Host one name, or it is refused
    When the helper command is run with 'send acceptance/features/appd/addresses/hosts.json --to <door>'
    Then the helper command's output has the following properties:
      | named.status   | 404 |
      | port.status    | 400 |
      | several.status | 400 |

    Examples: of the applications, of who manages them, and of a node
      | door                  |
      | http://127.0.0.1:8787 |
      | http://127.0.0.1:8786 |
      | http://127.0.0.1:8790 |
