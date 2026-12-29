Feature: Nested components
  A component can install other components as its children. A campaign is configured with a
  list of promotions and installs each one as a child of its own. The children are ordinary
  components: each waits for what it needs and owns its own effects. They belong to their
  parent: they are installed with it, replaced with it and removed with it.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: Installing a campaign installs its promotions as its children
    Given a PUT request to /_admin/apps/nested-install/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/nested-install/scopes/ecommerce/components
    And a request payload using an application/json holiday.json resource for 2nd ordered request
    And a 3rd ordered GET request to /_admin/apps/nested-install/scopes/ecommerce/components/holiday%3Eearly-bird
    And a 4th ordered POST request to /nested-install/ecommerce/quotes
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    And a 5th ordered GET request to /_admin/apps/nested-install/structure
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response payload properties for 2nd ordered response are:
      | components['ecommerce/holiday']             | active |
      | components['ecommerce/holiday>early-bird']  | active |
      | components['ecommerce/holiday>bundle-deal'] | active |
    And the response payload properties for 3rd ordered response are:
      | artifact                    | promotion@1.0.0       |
      | status                      | active                |
      | config.label                | Early bird            |
      | dependsOn.pricing           | ecommerce/pricing     |
      | registrationCount           | 1                     |
      | registrations[0].capability | ecommerce/cap:pricing |
    And the response payload properties for 4th ordered response are:
      | discounts[0].by | ecommerce/holiday>bundle-deal |
      | discounts[1].by | ecommerce/holiday>early-bird  |
      | discounts[2]    | undefined                     |
      | discount        | 3000                          |
      | total           | 7000                          |
    And the response payload properties for 5th ordered response are:
      | quiet                 | true |
      | summary.components    | 12   |
      | summary.active        | 12   |
      | summary.registrations | 4    |

  Scenario: Removing a campaign removes its promotions and nobody else's
    Given a PUT request to /_admin/apps/nested-remove/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/nested-remove/scopes/ecommerce/components
    And a request payload using an application/json holiday.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /_admin/apps/nested-remove/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact          | promotion@1.0.0 |
      | name              | clearance       |
      | config.label      | Clearance       |
      | config.percentOff | 20              |
    And the 3rd ordered request is executed
    And a 4th ordered DELETE request to /_admin/apps/nested-remove/scopes/ecommerce/components/holiday
    And a 5th ordered GET request to /_admin/apps/nested-remove/scopes/ecommerce/components/holiday%3Eearly-bird
    And a 6th ordered POST request to /nested-remove/ecommerce/quotes
    And a request payload using an application/json empty content template for 6th ordered request
    And the request payload properties for 6th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    And a 7th ordered GET request to /_admin/apps/nested-remove/structure
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    Then the 4th ordered response status code is 200
    And the response payload properties for 4th ordered response are:
      | components['ecommerce/holiday']             | undefined |
      | components['ecommerce/holiday>early-bird']  | undefined |
      | components['ecommerce/holiday>bundle-deal'] | undefined |
      | components['ecommerce/clearance']           | active    |
    And the 5th ordered response status code is 404
    And the response payload properties for 6th ordered response are:
      | discounts[0].by | ecommerce/clearance |
      | discounts[1]    | undefined           |
      | total           | 8000                |
    And the response payload properties for 7th ordered response are:
      | quiet                 | true |
      | summary.components    | 10   |
      | summary.registrations | 3    |

  Scenario: Replacing a campaign's configuration replaces its promotions
    Given a PUT request to /_admin/apps/nested-replace/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/nested-replace/scopes/ecommerce/components
    And a request payload using an application/json holiday.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/nested-replace/scopes/ecommerce/components/holiday
    And a request payload using an application/json holiday-revised.json resource for 3rd ordered request
    And a 4th ordered POST request to /nested-replace/ecommerce/quotes
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 3rd ordered response status code is 200
    And the response payload properties for 3rd ordered response are:
      | components['ecommerce/holiday']             | active    |
      | components['ecommerce/holiday>early-bird']  | active    |
      | components['ecommerce/holiday>last-call']   | active    |
      | components['ecommerce/holiday>bundle-deal'] | undefined |
    And the response payload properties for 4th ordered response are:
      | discounts[0].by     | ecommerce/holiday>early-bird |
      | discounts[0].amount | 1000                         |
      | discounts[1].by     | ecommerce/holiday>last-call  |
      | discounts[1].amount | 500                          |
      | discounts[2]        | undefined                    |
      | total               | 8500                         |

  Scenario: A campaign's promotions wait for pricing and start when it arrives
    Given a POST request to /_admin/apps/nested-waiting/scopes/ecommerce/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | catalog@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/nested-waiting/scopes/ecommerce/components
    And a request payload using an application/json holiday.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /_admin/apps/nested-waiting/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact | pricing@1.0.0 |
    And a 4th ordered POST request to /nested-waiting/ecommerce/quotes
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | components['ecommerce/holiday']             | active  |
      | components['ecommerce/holiday>early-bird']  | pending |
      | components['ecommerce/holiday>bundle-deal'] | pending |
    And the 3rd ordered response status code is 201
    And the response payload properties for 3rd ordered response are:
      | settled                                     | true   |
      | components['ecommerce/holiday>early-bird']  | active |
      | components['ecommerce/holiday>bundle-deal'] | active |
    And the response payload properties for 4th ordered response are:
      | discount | 3000 |
      | total    | 7000 |

  Scenario: A promotion that belongs to a campaign cannot be removed on its own
    Given a PUT request to /_admin/apps/nested-owned/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/nested-owned/scopes/ecommerce/components
    And a request payload using an application/json holiday.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered DELETE request to /_admin/apps/nested-owned/scopes/ecommerce/components/holiday%3Eearly-bird
    And a 4th ordered POST request to /nested-owned/ecommerce/quotes
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 3rd ordered response status code is 409
    And the response payload properties for 3rd ordered response are:
      | error.code    | OWNED                                                                                                  |
      | error.message | "holiday>early-bird" was installed by "holiday" and belongs to it: replace or remove "holiday" instead |
    And the response payload properties for 4th ordered response are:
      | discounts[1].by | ecommerce/holiday>early-bird |
      | total           | 7000                         |

  Scenario: A campaign that names two promotions alike fails and leaves neither behind
    Given a PUT request to /_admin/apps/nested-doubled/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/nested-doubled/scopes/ecommerce/components
    And a request payload using an application/json doubled.json resource for 2nd ordered request
    And a 3rd ordered GET request to /_admin/apps/nested-doubled/scopes/ecommerce/components/doubled
    And a 4th ordered POST request to /nested-doubled/ecommerce/quotes
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    And a 5th ordered GET request to /_admin/apps/nested-doubled
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response payload properties for 2nd ordered response are:
      | settled                               | true      |
      | components['ecommerce/doubled']       | failed    |
      | components['ecommerce/doubled>flash'] | undefined |
      | components['ecommerce/pricing']       | active    |
    And the response payload properties for 3rd ordered response are:
      | status          | failed                                       |
      | failure.message | ecommerce/doubled>flash is already installed |
    And the response payload properties for 4th ordered response are:
      | discounts | []    |
      | total     | 10000 |
    And the response payload properties for 5th ordered response are:
      | quiet      | true |
      | violations | []   |

  Scenario: A child installs children of its own, and each does its part
    Given a PUT request to /_admin/apps/nested-deep/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact      | noticeboard@1.0.0                                                                                                                                                                                                                                                                                                          |
      | scopes.main.components.paper.artifact      | bundle@1.0.0                                                                                                                                                                                                                                                                                                               |
      | scopes.main.components.paper.config.pieces | [{"name":"desk","artifact":"news-desk@1.0.0","config":{"pin":[{"operation":"page","id":"news","data":{"path":"news/:day"}}]}},{"name":"half","artifact":"bundle@1.0.0","config":{"pieces":[{"name":"weather","artifact":"pinner@1.0.0","config":{"pin":[{"operation":"note","id":"forecast","data":{"page":"news"}}]}}]}}] |
    And a 2nd ordered GET request to /nested-deep/main/board
    When the request is executed
    And the 2nd ordered request is executed
    Then the response payload properties are:
      | settled                               | true   |
      | components['main/paper']              | active |
      | components['main/paper>desk']         | active |
      | components['main/paper>half']         | active |
      | components['main/paper>half>weather'] | active |
    And the response payload properties for 2nd ordered response are:
      | pages | ["news"]     |
      | notes | ["forecast"] |

  @asvs:13.2.2
  Scenario: A component gives what it installs no secret that nobody gave it
    Given a PUT request to /_admin/secrets/nested-secret/key
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | value | nobody-is-told-this |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/nested-secret/composition
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | scopes.main.components.paper.artifact      | bundle@1.0.0                                                              |
      | scopes.main.components.paper.config.pieces | [{"name":"desk","artifact":"lookout@1.0.0","secret":"nested-secret/key"}] |
    And a 3rd ordered GET request to /_admin/apps/nested-secret/scopes/main/components/paper
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | components['main/paper']      | failed    |
      | components['main/paper>desk'] | undefined |
    And the response payload properties for 3rd ordered response are:
      | failure.message | it gives a component that it installs the secret "nested-secret/key", which it was not given itself: that is for the composition to say |

  Scenario: Removing a component removes its children and theirs
    Given a PUT request to /_admin/apps/nested-deep-remove/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact      | noticeboard@1.0.0                                                                                                                                                                                                                                                                                                          |
      | scopes.main.components.paper.artifact      | bundle@1.0.0                                                                                                                                                                                                                                                                                                               |
      | scopes.main.components.paper.config.pieces | [{"name":"desk","artifact":"news-desk@1.0.0","config":{"pin":[{"operation":"page","id":"news","data":{"path":"news/:day"}}]}},{"name":"half","artifact":"bundle@1.0.0","config":{"pieces":[{"name":"weather","artifact":"pinner@1.0.0","config":{"pin":[{"operation":"note","id":"forecast","data":{"page":"news"}}]}}]}}] |
    And the request is executed
    And a 2nd ordered DELETE request to /_admin/apps/nested-deep-remove/scopes/main/components/paper
    And a 3rd ordered GET request to /nested-deep-remove/main/board
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | components['main/board']              | active    |
      | components['main/paper']              | undefined |
      | components['main/paper>half']         | undefined |
      | components['main/paper>half>weather'] | undefined |
    And the response payload properties for 3rd ordered response are:
      | pages | [] |
      | notes | [] |

  Scenario: A child whose own child was never published fails, says which, and leaves the rest running
    Given a PUT request to /_admin/apps/nested-deep-missing/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact      | noticeboard@1.0.0                                                                                                                                                                                                                                                                                                           |
      | scopes.main.components.paper.artifact      | bundle@1.0.0                                                                                                                                                                                                                                                                                                                |
      | scopes.main.components.paper.config.pieces | [{"name":"desk","artifact":"news-desk@1.0.0","config":{"pin":[{"operation":"page","id":"news","data":{"path":"news/:day"}}]}},{"name":"half","artifact":"bundle@1.0.0","config":{"pieces":[{"name":"weather","artifact":"nowhere@1.0.0","config":{"pin":[{"operation":"note","id":"forecast","data":{"page":"news"}}]}}]}}] |
    And a 2nd ordered GET request to /_admin/apps/nested-deep-missing/scopes/main/components/paper%3Ehalf
    And a 3rd ordered GET request to /nested-deep-missing/main/board
    When the request is executed
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties are:
      | components['main/paper']              | active    |
      | components['main/paper>desk']         | active    |
      | components['main/paper>half']         | failed    |
      | components['main/paper>half>weather'] | undefined |
    And the response payload properties for 2nd ordered response are:
      | status          | failed                                        |
      | failure.message | artifact nowhere@1.0.0 has not been published |
    And the response payload properties for 3rd ordered response are:
      | pages | ["news"] |
      | notes | []       |
