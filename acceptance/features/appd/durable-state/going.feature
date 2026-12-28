Feature: A record goes when nothing is in it, or when its time is over
  What a component stores belongs to its records, and stays for as long as the component wants it. A record
  that was emptied goes altogether, with everything that was ever in it. For each kind of record its team may say
  how long one stays after it was last changed; where it says nothing, for good. For somebody who only looks
  nothing is stored. Once a record is gone nothing that was in it is left in the cloud, nor on a device as soon as
  that is back, and what is done to it then begins a new one.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |

  Scenario: A record whose kind has an end goes when nobody has changed it for that long, however often somebody looks
    Given a PUT request to /_admin/apps/going-ends/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /going-ends/main/cloakroom/box/seven/coat
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property note is "a green one" for 2nd ordered request
    And the 2nd ordered request is executed
    When the helper command is run with 'until /going-ends/main/cloakroom/box/seven has.coat=undefined --within 60'
    Then the 2nd ordered response status code is 201
    And the response payload property has.coat is "a green one" for 2nd ordered response
    And the helper command's output has the following properties:
      | has | {} |

  Scenario: What is done to a record that is gone begins a new one
    Given a PUT request to /_admin/apps/going-anew/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /going-anew/main/cloakroom/box/seven/coat
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property note is "a green one" for 2nd ordered request
    And the 2nd ordered request is executed
    And the helper command is run with 'until /going-anew/main/cloakroom/box/seven has.coat=undefined --within 60'
    And a 3rd ordered PUT request to /going-anew/main/cloakroom/box/seven/hat
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload property note is "a straw one" for 3rd ordered request
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 201
    And the response payload properties for 3rd ordered response are:
      | has.hat  | a straw one |
      | has.coat | undefined   |

  Scenario: A record that is emptied goes altogether
    Given a PUT request to /_admin/apps/going-empty/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /going-empty/main/cloakroom/hook/seven?leave=coat&note=green
    And the 2nd ordered request is executed
    And a 3rd ordered GET request to /_admin/apps/going-empty/entities/main/hook/seven
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /going-empty/main/cloakroom/hook/seven?take=coat
    When the 4th ordered request is executed
    And the helper command is run with 'until /_admin/apps/going-empty/entities/main/hook/seven owner=null --within 60'
    Then the response payload property has.coat is "green" for 2nd ordered response
    And the response payload property owner.artifact is "cloakroom@1.0.0" for 3rd ordered response
    And the helper command's output has the following properties:
      | owner | null |

  Scenario: Looking at a record that nobody has begun does not begin one
    Given a PUT request to /_admin/apps/going-look/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /going-look/main/cloakroom/hook/seven
    And a 3rd ordered GET request to /_admin/apps/going-look/entities/main/hook/seven
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | has | {} |
    And the response payload property owner is null for 3rd ordered response

  Scenario: A device that was cut off meanwhile has nothing of it as soon as it is back
    Given a PUT request to /_admin/apps/going-device/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /going-device/main/cloakroom/hook/seven?leave=coat&note=green
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/going-device on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | going-device    |
    And the request is executed on edge
    And a 2nd ordered GET request to /@going-device/going-device/main/cloakroom/hook/seven on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/going-device/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/going-device/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered GET request to /@going-device/going-device/main/cloakroom/hook/seven on edge
    And the 5th ordered request is executed on edge
    And a 3rd ordered GET request to /going-device/main/cloakroom/hook/seven?take=coat
    And the 3rd ordered request is executed
    And a 6th ordered POST request to /_edge/nodes/going-device/link on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload properties for 6th ordered request on edge are:
      | up | true |
    And a 7th ordered POST request to /_edge/nodes/going-device/sync on edge
    And a 8th ordered POST request to /_edge/nodes/going-device/link on edge
    And a request payload using an application/json empty content template for 8th ordered request on edge
    And the request payload properties for 8th ordered request on edge are:
      | up | false |
    And a 9th ordered GET request to /@going-device/going-device/main/cloakroom/hook/seven on edge
    When the 6th ordered request is executed on edge
    And the 7th ordered request is executed on edge
    And the 8th ordered request is executed on edge
    And the 9th ordered request is executed on edge
    Then the response header x-appd-offline is '"true"' for 5th ordered response on edge
    And the response payload property has.coat is "green" for 5th ordered response on edge
    And the response header x-appd-offline is '"true"' for 9th ordered response on edge
    And the response payload properties for 9th ordered response on edge are:
      | has | {} |

  Scenario: What was done to it on a device that was cut off begins a new one
    Given a PUT request to /_admin/apps/going-later/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /going-later/main/cloakroom/hook/seven?leave=coat&note=green
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/going-later on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | going-later     |
    And the request is executed on edge
    And a 2nd ordered GET request to /@going-later/going-later/main/cloakroom/hook/seven on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/going-later/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/going-later/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered PUT request to /@going-later/going-later/main/cloakroom/hook/seven/hat on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload property note is "straw" for 5th ordered request on edge
    And the 5th ordered request is executed on edge
    And a 3rd ordered GET request to /going-later/main/cloakroom/hook/seven?take=coat
    And the 3rd ordered request is executed
    And a 6th ordered POST request to /_edge/nodes/going-later/link on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload properties for 6th ordered request on edge are:
      | up | true |
    And a 7th ordered POST request to /_edge/nodes/going-later/sync on edge
    And a 4th ordered GET request to /going-later/main/cloakroom/hook/seven
    When the 6th ordered request is executed on edge
    And the 7th ordered request is executed on edge
    And the 4th ordered request is executed
    Then the response payload properties for 5th ordered response on edge are:
      | has.coat | green |
      | has.hat  | straw |
    And the response payload properties for 4th ordered response are:
      | has.hat  | straw     |
      | has.coat | undefined |

  Scenario: Records that are settled by merge have no end, since somebody who is cut off may still be writing to one
    Given a PUT request to /_admin/apps/going-merged/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | merged-cloakroom@1.0.0 |
    When the request is executed
    Then the response status code is 400
    And the response payload properties are:
      | error.code    | BAD_MANIFEST                                                                                                                                                       |
      | error.message | merged-cloakroom@1.0.0 says how long "box" is kept, and that it is settled by merge: a node that is cut off may still be writing to its copy of one, so these stay |

  @cloud
  Scenario: Nothing of it is left in either region, with whoever follows what is written, or on a disk
    Given the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |
    And the first-search command with the following properties:
      | command | mise exec -- node acceptance/cloud/holds.mjs |
      | dir     | ..                                           |
      | timeout | 8m                                           |
    And the last-search command with the following properties:
      | command | mise exec -- node acceptance/cloud/holds.mjs |
      | dir     | ..                                           |
      | timeout | 8m                                           |
    And the own-cloud command is run with "going-nowhere"
    And a PUT request to /_admin/apps/going-nowhere/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /going-nowhere/main/cloakroom/hook/emptied?leave=coat&note=word-emptied-6c1f0b
    And the 2nd ordered request is executed
    And a 3rd ordered GET request to /going-nowhere/main/cloakroom/hook/stays?leave=coat&note=word-stays-93d2e7
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /going-nowhere/main/cloakroom/box/ended?leave=coat&note=word-ended-b84a55
    And the 4th ordered request is executed
    And the first-search command is run with 'going-nowhere word-emptied-6c1f0b word-stays-93d2e7 --until everywhere'
    And a 5th ordered GET request to /going-nowhere/main/cloakroom/hook/emptied?take=coat
    And a 6th ordered GET request to /going-nowhere/main/cloakroom/hook/stays
    When the 5th ordered request is executed
    And the first-search command is run with 'going-nowhere word-emptied-6c1f0b word-ended-b84a55 --until nowhere'
    And the last-search command is run with 'going-nowhere word-stays-93d2e7'
    And the 6th ordered request is executed
    Then the first-search command's output has the following properties:
      | word-emptied-6c1f0b | [] |
      | word-ended-b84a55   | [] |
    And the last-search command's output contains "bucket east"
    And the last-search command's output contains "bucket west"
    And the response payload properties for 6th ordered response are:
      | has.coat | word-stays-93d2e7 |
