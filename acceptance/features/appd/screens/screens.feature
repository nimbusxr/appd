Feature: Screens are a contract a shell keeps
  A shell is a component other components put screens on. appd comes with one. Installed as
  "desk" it provides desk.ui and serves /desk and everything under it; it owns how things
  look, and no screen. A screen has one owner, which claims it and says what follows its name
  in an address. Other components put panels on it and ways in to it by its name, and wait
  while nobody has declared it. One address is the page for a browser and, for anything else
  that asks, what the screen is made of. None of this is about shops: the application here is
  a help desk with tickets.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |

  Scenario: A screen is at the address its owner declared, and is told what the address says
    Given a PUT request to /_admin/apps/screens-address/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                               |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                  |
      | scopes.main.components.desk.config.brand      | Help desk                                                                    |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                |
      | scopes.main.components.placard.config.screens | [{"at":"ticket/:id","title":"Ticket"}]                                       |
      | scopes.main.components.placard.config.panels  | [{"id":"ticket","screen":"ticket","slot":"main","says":"Ticket {id}, open"}] |
    And the request is executed
    And a 2nd ordered GET request to /screens-address/main/desk/ticket/T-7
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | shell.kind               | desk             |
      | shell.brand              | Help desk        |
      | screen.name              | ticket           |
      | screen.params.id         | T-7              |
      | screen.title             | Ticket           |
      | screen.from              | main/placard     |
      | panels[0].id             | ticket           |
      | panels[0].from           | main/placard     |
      | panels[0].blocks[0].text | Ticket T-7, open |
      | panels[1]                | undefined        |

  Scenario: A part that says it is the same on every screen is told nothing of the one that somebody is on
    Given a PUT request to /_admin/apps/screens-alike/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                                                                                                      |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                                         |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                                                                                       |
      | scopes.main.components.placard.config.screens | [{"at":"ticket/:id","title":"Ticket"}]                                                                                                              |
      | scopes.main.components.placard.config.panels  | [{"id":"notice","screen":"*","slot":"announce","says":"Not told: {id}","alike":true},{"id":"other","screen":"*","slot":"main","says":"Told: {id}"}] |
    And the request is executed
    And a 2nd ordered GET request to /screens-alike/main/desk/ticket/T-7
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | panels[0].id             | notice         |
      | panels[0].blocks[0].text | Not told: {id} |
      | panels[1].id             | other          |
      | panels[1].blocks[0].text | Told: T-7      |

  Scenario: Where nothing says who people are, a screen is there for everybody
    Given a PUT request to /_admin/apps/screens-nobody/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                        |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                      |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Home"}]                                     |
      | scopes.main.components.placard.config.panels  | [{"id":"hours","screen":"home","slot":"main","says":"Open today"}] |
    And the request is executed
    And a 2nd ordered GET request to /screens-nobody/main/desk
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | screen.name              | home       |
      | panels[0].blocks[0].text | Open today |
      | who                      | null       |
      | session                  | null       |

  Scenario: An address goes as deep as its owner says, and its fixed parts name the screen
    Given a PUT request to /_admin/apps/screens-deep/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                                      |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                         |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                       |
      | scopes.main.components.placard.config.screens | [{"at":"ticket/:id","title":"Ticket"},{"at":"ticket/:id/reply/:n","title":"Reply"}] |
      | scopes.main.components.placard.config.panels  | [{"id":"reply","screen":"ticket/reply","slot":"main","says":"Reply {n} to {id}"}]   |
    And the request is executed
    And a 2nd ordered GET request to /screens-deep/main/desk/ticket/T-7/reply/2
    And a 3rd ordered GET request to /screens-deep/main/desk/ticket/T-7
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | screen.name              | ticket/reply   |
      | screen.params.id         | T-7            |
      | screen.params.n          | "2"            |
      | screen.title             | Reply          |
      | panels[0].blocks[0].text | Reply 2 to T-7 |
    And the response payload properties for 3rd ordered response are:
      | screen.name      | ticket    |
      | screen.params.id | T-7       |
      | panels[0]        | undefined |

  Scenario: A way in leads to the screen of what one is looking at, and is not there where one looks at nothing of the kind
    Given a PUT request to /_admin/apps/screens-ways/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                                                                           |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                              |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                                                            |
      | scopes.main.components.placard.config.screens | [{"at":"tickets","title":"Open tickets"},{"at":"ticket/:id","title":"Ticket"},{"at":"ticket/:id/reply","title":"Reply"}] |
      | scopes.main.components.placard.config.ways    | [{"id":"reply","label":"Replies","to":"ticket/reply"}]                                                                   |
    And the request is executed
    And a 2nd ordered GET request to /screens-ways/main/desk/ticket/T-7
    And a 3rd ordered GET request to /screens-ways/main/desk/tickets
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | screen.name  | ticket           |
      | nav[0].label | Replies          |
      | nav[0].to    | ticket/T-7/reply |
    And the response payload properties for 3rd ordered response are:
      | screen.name | tickets   |
      | nav[0]      | undefined |

  Scenario: A browser is told that a page and what it is made of have the same address, so that it never keeps one for the other
    Given a PUT request to /_admin/apps/screens-both/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                         |
      | scopes.main.components.desk.artifact          | shell@1.0.0                            |
      | scopes.main.components.desk.web               | leaflet@1.0.0                          |
      | scopes.main.components.placard.artifact       | placard@1.0.0                          |
      | scopes.main.components.placard.config.screens | [{"at":"ticket/:id","title":"Ticket"}] |
    And the request is executed
    And a 2nd ordered GET request to /screens-both/main/desk/ticket/T-7
    And the request header accept is "text/html" for 2nd ordered request
    And a 3rd ordered GET request to /screens-both/main/desk/ticket/T-7
    And the request header accept is "application/json" for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response headers for 2nd ordered response match:
      | content-type | ^text/html(;.*)?$            |
      | vary         | ^accept(, accept-encoding)?$ |
    And the response headers for 3rd ordered response match:
      | content-type | ^application/json(;.*)?$ |
      | vary         | ^accept$                 |

  Scenario: A node tells a browser the same, with the origin and without it
    Given a PUT request to /_admin/apps/screens-both-node/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                         |
      | scopes.main.components.desk.artifact          | shell@1.0.0                            |
      | scopes.main.components.desk.web               | leaflet@1.0.0                          |
      | scopes.main.components.placard.artifact       | roaming-placard@1.0.0                  |
      | scopes.main.components.placard.config.screens | [{"at":"ticket/:id","title":"Ticket"}] |
    And the request is executed
    And a PUT request to /_edge/nodes/screens-both-node on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}   |
      | app    | screens-both-node |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/screens-both-node/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@screens-both-node/screens-both-node/main/desk/ticket/T-7 on edge
    And the request header accept is "text/html" for 3rd ordered request on edge
    And a 4th ordered GET request to /@screens-both-node/screens-both-node/main/desk/ticket/T-7 on edge
    And the request header accept is "application/json" for 4th ordered request on edge
    And a 5th ordered POST request to /_edge/nodes/screens-both-node/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | false |
    And a 6th ordered GET request to /@screens-both-node/screens-both-node/main/desk/ticket/T-7 on edge
    And the request header accept is "application/json" for 6th ordered request on edge
    When the 3rd ordered request is executed on edge
    And the 4th ordered request is executed on edge
    And the 5th ordered request is executed on edge
    And the 6th ordered request is executed on edge
    Then the response headers for 3rd ordered response on edge match:
      | content-type | ^text/html(;.*)?$            |
      | vary         | ^accept(, accept-encoding)?$ |
    And the response headers for 4th ordered response on edge match:
      | content-type | ^application/json(;.*)?$ |
      | vary         | ^accept$                 |
    And the 6th ordered response status code is 200 on edge
    And the response headers for 6th ordered response on edge match:
      | content-type | ^application/json(;.*)?$ |
      | vary         | ^accept$                 |

  Scenario: The shell's own address is the screen it is told to start on
    Given a PUT request to /_admin/apps/screens-home/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                        |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                           |
      | scopes.main.components.desk.config.home       | tickets                                                               |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                         |
      | scopes.main.components.placard.config.screens | [{"at":"tickets","title":"Open tickets"}]                             |
      | scopes.main.components.placard.config.panels  | [{"id":"open","screen":"tickets","slot":"main","says":"Nothing yet"}] |
      | scopes.main.components.placard.config.ways    | [{"id":"tickets","label":"Tickets","to":"tickets"}]                   |
    And the request is executed
    And a 2nd ordered GET request to /screens-home/main/desk
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | shell.home               | tickets      |
      | screen.name              | tickets      |
      | screen.title             | Open tickets |
      | nav[0].label             | Tickets      |
      | nav[0].to                | tickets      |
      | panels[0].blocks[0].text | Nothing yet  |

  Scenario: An address no screen is at says so, as a screen
    Given a PUT request to /_admin/apps/screens-nowhere/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                         |
      | scopes.main.components.desk.artifact          | shell@1.0.0                            |
      | scopes.main.components.placard.artifact       | placard@1.0.0                          |
      | scopes.main.components.placard.config.screens | [{"at":"ticket/:id","title":"Ticket"}] |
    And the request is executed
    And a 2nd ordered GET request to /screens-nowhere/main/desk/ticket/T-7/history
    And a 3rd ordered GET request to /screens-nowhere/main/desk/invoices
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 404
    And the response payload properties for 2nd ordered response are:
      | error.code    | NO_SCREEN                                         |
      | error.message | no screen of "desk.ui" is at "ticket/T-7/history" |
    And the 3rd ordered response status code is 404
    And the response payload properties for 3rd ordered response are:
      | error.code | NO_SCREEN |

  Scenario: A screen has one owner, and a second component that claims it is refused before anything runs
    Given a PUT request to /_admin/apps/screens-owner/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                         |
      | scopes.main.components.desk.artifact          | shell@1.0.0                            |
      | scopes.main.components.placard.artifact       | placard@1.0.0                          |
      | scopes.main.components.placard.config.screens | [{"at":"ticket/:id","title":"Ticket"}] |
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/screens-owner/scopes/main/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact       | rival@1.0.0                           |
      | config.screens | [{"at":"ticket/:n","title":"Theirs"}] |
    And a 3rd ordered GET request to /screens-owner/main/desk/ticket/T-7
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 409
    And the response payload properties for 2nd ordered response are:
      | error.code    | CONFLICT                                                                            |
      | error.message | main/rival and main/placard both claim screen "ticket" of "desk.ui" in scope "main" |
    And the response payload properties for 3rd ordered response are:
      | screen.from      | main/placard |
      | screen.params.id | T-7          |

  Scenario: A panel for a screen nobody has declared waits, and the wiring says what for
    Given a PUT request to /_admin/apps/screens-waits/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                                                                                       |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                          |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                                                                        |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Desk"}]                                                                                                       |
      | scopes.main.components.guest.artifact         | guest@1.0.0                                                                                                                          |
      | scopes.main.components.guest.config.panels    | [{"id":"hours","screen":"home","slot":"side","says":"Open nine to five"},{"id":"sla","screen":"report","slot":"main","says":"Late"}] |
      | scopes.main.components.guest.config.ways      | [{"id":"reports","label":"Reports","to":"report"}]                                                                                   |
    And the request is executed
    And a 2nd ordered GET request to /screens-waits/main/desk
    And a 3rd ordered GET request to /_admin/apps/screens-waits/wiring
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | screen.name              | home              |
      | panels[0].id             | hours             |
      | panels[0].blocks[0].text | Open nine to five |
      | panels[1]                | undefined         |
      | nav[0]                   | undefined         |
    And the response payload properties for 3rd ordered response are:
      | scopes.main.guest.status | active                      |
      | waiting[0].component     | guest                       |
      | waiting[0].what          | nav "reports" of desk.ui    |
      | waiting[0].why           | there is no screen "report" |
      | waiting[1].what          | panel "sla" of desk.ui      |
      | waiting[1].why           | there is no screen "report" |
      | waiting[2]               | undefined                   |

  Scenario: A link names a screen, the shell makes its address, and a link to a screen nobody has declared is left out
    Given a PUT request to /_admin/apps/screens-links/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                                                                                                                                                                    |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                                                                                                       |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                                                                                                                                                     |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Desk"},{"at":"ticket/:id/reply/:n","title":"Reply"}]                                                                                                                                       |
      | scopes.main.components.guest.artifact         | guest@1.0.0                                                                                                                                                                                                       |
      | scopes.main.components.guest.config.panels    | [{"id":"latest","screen":"home","slot":"main","says":"Latest","links":[{"label":"Second reply","screen":"ticket/reply","with":{"id":"T-7","n":"2"}},{"label":"Invoice","screen":"invoice","with":{"id":"I-1"}}]}] |
    And the request is executed
    And a 2nd ordered GET request to /screens-links/main/desk
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | panels[0].id                   | latest             |
      | panels[0].blocks[0].text       | Latest             |
      | panels[0].blocks[1].link.label | Second reply       |
      | panels[0].blocks[1].link.to    | ticket/T-7/reply/2 |
      | panels[0].blocks[2]            | undefined          |

  Scenario: What a button sends is its component's own, a field of it called "to" as well
    Given a PUT request to /_admin/apps/screens-sends/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                                                                                                                                  |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                                                                     |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                                                                                                                                   |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Desk"}]                                                                                                                                                  |
      | scopes.main.components.placard.config.panels  | [{"id":"lift","screen":"home","slot":"main","says":"The lift is out","buttons":[{"label":"Hand it over","path":"/placards/T-7","sends":{"ticket":"T-7","to":{"name":"Ada"}}}]}] |
    And the request is executed
    And a 2nd ordered GET request to /screens-sends/main/desk
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | panels[0].blocks[1].action.label        | Hand it over |
      | panels[0].blocks[1].action.body.ticket  | T-7          |
      | panels[0].blocks[1].action.body.to.name | Ada          |

  Scenario: One shell installed under two names is two shells
    Given a PUT request to /_admin/apps/screens-names/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                 |
      | scopes.main.components.desk.artifact          | shell@1.0.0                    |
      | scopes.main.components.kiosk.artifact         | shell@1.0.0                    |
      | scopes.main.components.kiosk.config.signIn    | enter                          |
      | scopes.main.components.placard.artifact       | placard@1.0.0                  |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Desk"}] |
    And the request is executed
    And a 2nd ordered GET request to /screens-names/main/desk
    And a 3rd ordered GET request to /screens-names/main/kiosk
    And a 4th ordered GET request to /_admin/apps/screens-names/wiring
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | shell.kind   | desk         |
      | shell.signIn | null         |
      | screen.name  | home         |
      | screen.from  | main/placard |
    And the 3rd ordered response status code is 404
    And the response payload properties for 3rd ordered response are:
      | shell.kind   | kiosk     |
      | shell.signIn | enter     |
      | error.code   | NO_SCREEN |
    And the response payload properties for 4th ordered response are:
      | scopes.main.desk.artifact                           | shell@1.0.0 |
      | scopes.main.desk.provides[0].capability             | desk.ui     |
      | scopes.main.desk.provides[0].implements.screens.at  | /desk       |
      | scopes.main.desk.serves[0].path                     | /desk/*     |
      | scopes.main.kiosk.artifact                          | shell@1.0.0 |
      | scopes.main.kiosk.provides[0].capability            | kiosk.ui    |
      | scopes.main.kiosk.provides[0].implements.screens.at | /kiosk      |
      | scopes.main.kiosk.serves[0].path                    | /kiosk/*    |

  Scenario: A shell wears what its application gave it, and no other application's look
    Given a PUT request to /_admin/apps/screens-look/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                     |
      | scopes.main.components.desk.artifact          | shell@1.0.0                        |
      | scopes.main.components.desk.config.brand      | Help desk                          |
      | scopes.main.components.desk.config.accent     | "#0a5c4a"                          |
      | scopes.main.components.desk.config.mark       | data:image/png;base64,iVBORw0KGgo= |
      | scopes.main.components.plain.artifact         | shell@1.0.0                        |
      | scopes.main.components.plain.config.accent    | red;background:url(x)              |
      | scopes.main.components.placard.artifact       | placard@1.0.0                      |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Home"}]     |
    And the request is executed
    And a 2nd ordered GET request to /screens-look/main/desk
    And a 3rd ordered GET request to /screens-look/main/plain
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | shell.brand  | Help desk                          |
      | shell.accent | "#0a5c4a"                          |
      | shell.mark   | data:image/png;base64,iVBORw0KGgo= |
    And the response payload properties for 3rd ordered response are:
      | shell.brand  | plain |
      | shell.accent | null  |
      | shell.mark   | null  |

  Scenario: An application that is given another colour has it on the pages that are open
    Given a PUT request to /_admin/apps/screens-dressed/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact       | shell@1.0.0      |
      | scopes.main.components.desk.web            | plain-web@1.0.0  |
      | scopes.main.components.desk.config.brand   | Help desk        |
      | scopes.main.components.desk.config.accent  | #0b6e4f          |
      | scopes.main.components.blackboard.artifact | blackboard@1.0.0 |
    And the request is executed
    And a 2nd ordered PATCH request to /_admin/apps/screens-dressed/scopes/main/components/desk
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | config.brand  | Help desk |
      | config.accent | #5b2a86   |
    And the desk web app with the following properties:
      | url | ${sys:host.url}/screens-dressed/main |
    And the "/desk/board" page is opened
    And the "Two and two is four" button is shown
    And the "Help desk" element has the style attribute "--accent: #0b6e4f;"
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the "Help desk" element has the style attribute "--accent: #5b2a86;"
    And the "Two and two is four" button is shown

  Scenario: Whoever goes on does not wait for the screen they left
    Given a PUT request to /_admin/apps/screens-on/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                                                                                                                                                                            |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                                                                                                                                                                               |
      | scopes.main.components.desk.web               | hartwell-web@1.0.0                                                                                                                                                                                                        |
      | scopes.main.components.placard.artifact       | roaming-placard@1.0.0                                                                                                                                                                                                     |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Desk"},{"at":"tickets","title":"Open tickets"},{"at":"ticket","title":"The latest"}]                                                                                                               |
      | scopes.main.components.placard.config.ways    | [{"id":"tickets","label":"Tickets","to":"tickets"},{"id":"latest","label":"The latest","to":"ticket"}]                                                                                                                    |
      | scopes.main.components.placard.config.panels  | [{"id":"home","screen":"home","slot":"main","says":"Good morning"},{"id":"tickets","screen":"tickets","slot":"main","says":"One is open"},{"id":"ticket","screen":"ticket","slot":"main","says":"The lift is out again"}] |
    And the request is executed
    And the wire fault proxy with the following properties:
      | url | http://127.0.0.1:8474 |
    And the desk web app with the following properties:
      | url | http://127.0.0.1:8804/screens-on/main |
    And the "/desk" page is opened
    And within 30s the page shows "Works without a connection."
    And the screens-on connection is slowed by 7s
    When the "Tickets" link is clicked
    And the "The latest" link is clicked
    Then within 11s the page shows "The lift is out again"

  @waits
  Scenario: An open page hears of a change after a quiet minute
    Given a PUT request to /_admin/apps/screens-quiet/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                 |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                    |
      | scopes.main.components.desk.web               | hartwell-web@1.0.0                                             |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                  |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Desk"}]                                 |
      | scopes.main.components.placard.config.panels  | [{"id":"lift","screen":"home","slot":"main","placard":"lift"}] |
    And the request is executed
    And a 2nd ordered PUT request to /screens-quiet/main/placards/lift
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | says | The lift works |
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /screens-quiet/main/placards/lift
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | says | The lift is out again |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |
    And the desk web app with the following properties:
      | url | ${sys:host.url}/screens-quiet/main |
    And the "/desk" page is opened
    And the page shows "The lift works"
    And the helper command is run with "until /screens-quiet/main/placards/lift placard=lift --steady 60 --within 90"
    When the 3rd ordered request is executed
    Then within 5s the page shows "The lift is out again"
    And the 3rd ordered response status code is 200
