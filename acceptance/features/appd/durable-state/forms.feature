Feature: A version runs only where it can read all that may be stored
  A record stays in the form it was stored in until somebody changes it, and that can be years. A form has a number, and
  each version says in its manifest which one it stores a kind of record in ("schema") and which others it can read
  ("reads"). appd keeps every form that a kind was ever stored in. A version that cannot read them all is refused before
  anything changes, and so is the version from before, if somebody goes back to it. Where that has to be done all the
  same it is done by force: a record that cannot be read then answers with an error, and all others work.
  A cloakroom's hooks are stored in form 1 by 1.0.0, and in form 2 by 2.0.0 and by 2.1.0, which alone of the two says that
  it can read form 1. 3.0.0 stores them in form 3, and says that it can read form 2.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |

  Scenario: A version that cannot read what the one before it stored is refused, and nothing changes
    Given a PUT request to /_admin/apps/forms-next/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /forms-next/main/cloakroom/hook/seven/coat
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property note is "a green one" for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/forms-next/scopes/main/components/cloakroom
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload property artifact is "cloakroom@2.0.0" for 3rd ordered request
    And a 4th ordered GET request to /forms-next/main/cloakroom/hook/seven
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 3rd ordered response status code is 409
    And the response payload properties for 3rd ordered response are:
      | error.code    | UNREADABLE                                                                                                                                                                                                                                                                                                   |
      | error.message | cloakroom@2.0.0 cannot read every "hook" there is in scope "main": some may still be at schema 1 (stored by cloakroom@1.0.0). Once its code can read these, say "reads": [1] of "hook" in its manifest. With --force it is done all the same: such a record then answers with an error, and all others work. |
    And the response header x-served-by is "cloakroom@1.0.0" for 4th ordered response
    And the response payload property has.coat is "a green one" for 4th ordered response

  Scenario: A composition with such a version in it is refused whole
    Given a PUT request to /_admin/apps/forms-whole/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/forms-whole/composition
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | scopes.main.components.cloakroom.artifact | cloakroom@2.0.0 |
      | scopes.main.components.tally.artifact     | two-steps@1.0.0 |
    And a 3rd ordered GET request to /_admin/apps/forms-whole/structure
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 409
    And the response payload property error.code is "UNREADABLE" for 2nd ordered response
    And the response payload properties for 3rd ordered response are:
      | structure.components['main/cloakroom'].artifact | cloakroom@1.0.0 |
      | structure.components['main/tally']              | undefined       |

  Scenario: What was stored before the version before counts as well
    Given a PUT request to /_admin/apps/forms-older/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/forms-older/scopes/main/components/cloakroom
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property artifact is "cloakroom@2.1.0" for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/forms-older/scopes/main/components/cloakroom
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload property artifact is "cloakroom@3.0.0" for 3rd ordered request
    When the 3rd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the 3rd ordered response status code is 409
    And the response payload property error.message is 'cloakroom@3.0.0 cannot read every "hook" there is in scope "main": some may still be at schema 1 (stored by cloakroom@1.0.0). Once its code can read these, say "reads": [1, 2] of "hook" in its manifest. With --force it is done all the same: such a record then answers with an error, and all others work.' for 3rd ordered response

  Scenario: Going back to a version that cannot read what was stored since is refused too
    Given a PUT request to /_admin/apps/forms-return/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/forms-return/scopes/main/components/cloakroom
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property artifact is "cloakroom@2.1.0" for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/forms-return/scopes/main/components/cloakroom
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload property artifact is "cloakroom@1.0.0" for 3rd ordered request
    And a 4th ordered GET request to /_admin/apps/forms-return/scopes/main/components/cloakroom
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 3rd ordered response status code is 409
    And the response payload property error.code is "UNREADABLE" for 3rd ordered response
    And the response payload property artifact is "cloakroom@2.1.0" for 4th ordered response

  Scenario: Going back by force leaves unread only what was stored since
    Given a PUT request to /_admin/apps/forms-back/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /forms-back/main/cloakroom/hook/seven/coat
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property note is "a green one" for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/forms-back/scopes/main/components/cloakroom
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload property artifact is "cloakroom@2.1.0" for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered PUT request to /forms-back/main/cloakroom/hook/eight/hat
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload property note is "a straw one" for 4th ordered request
    And the 4th ordered request is executed
    And a 5th ordered GET request to /forms-back/main/cloakroom/hook/seven
    And the 5th ordered request is executed
    And a 6th ordered PUT request to /_admin/apps/forms-back/scopes/main/components/cloakroom?force=true
    And a request payload using an application/json empty content template for 6th ordered request
    And the request payload property artifact is "cloakroom@1.0.0" for 6th ordered request
    And a 7th ordered GET request to /forms-back/main/cloakroom/hook/seven
    And a 8th ordered GET request to /forms-back/main/cloakroom/hook/eight
    When the 6th ordered request is executed
    And the 7th ordered request is executed
    And the 8th ordered request is executed
    Then the response header x-served-by is "cloakroom@2.1.0" for 5th ordered response
    And the 6th ordered response status code is 200
    And the response payload property warnings[0] is 'cloakroom@1.0.0 cannot read every "hook" there is in scope "main": some may still be at schema 2 (stored by cloakroom@2.1.0). Once its code can read these, say "reads": [2] of "hook" in its manifest. Until then such a record answers with an error, and all others work.' for 6th ordered response
    And the response header x-served-by is "cloakroom@1.0.0" for 7th ordered response
    And the response payload property has.coat is "a green one" for 7th ordered response
    And the 8th ordered response status code is 502
    And the response payload property error.message is "hook/eight is stored at schema 2, which cloakroom@1.0.0 (schema 1) does not declare it can read" for 8th ordered response

  Scenario: A device that is cut off takes nothing from another that nobody on it can read yet
    Given a PUT request to /_admin/apps/forms-apart/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | shared-cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /forms-apart/main/cloakroom/hook/seven/coat
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property note is "a green one" for 2nd ordered request
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/forms-apart-a on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}                         |
      | app    | forms-apart                             |
      | scopes | ["main"]                                |
      | peers  | ["${sys:edge.url}/_mesh/forms-apart-b"] |
    And the request is executed on edge
    And a 2nd ordered PUT request to /_edge/nodes/forms-apart-b on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | origin | ${sys:host.url}                         |
      | app    | forms-apart                             |
      | scopes | ["main"]                                |
      | peers  | ["${sys:edge.url}/_mesh/forms-apart-a"] |
    And the 2nd ordered request is executed on edge
    And the appd command is run with 'enrol forms-apart forms-apart-a --node http://127.0.0.1:8790 --scopes main'
    And the appd command is run with 'enrol forms-apart forms-apart-b --node http://127.0.0.1:8790 --scopes main'
    And a 3rd ordered GET request to /@forms-apart-a/forms-apart/main/cloakroom/hook/seven on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/forms-apart-a/sync on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/forms-apart-a/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | false |
    And the 5th ordered request is executed on edge
    And a 3rd ordered PUT request to /_admin/apps/forms-apart/scopes/main/components/cloakroom
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload property artifact is "shared-cloakroom@2.0.0" for 3rd ordered request
    And the 3rd ordered request is executed
    And a 6th ordered GET request to /@forms-apart-b/forms-apart/main/cloakroom/hook/seven on edge
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /_edge/nodes/forms-apart-b/sync on edge
    And the 7th ordered request is executed on edge
    And a 8th ordered POST request to /_edge/nodes/forms-apart-b/link on edge
    And a request payload using an application/json empty content template for 8th ordered request on edge
    And the request payload properties for 8th ordered request on edge are:
      | up | false |
    And the 8th ordered request is executed on edge
    And a 9th ordered PUT request to /@forms-apart-b/forms-apart/main/cloakroom/hook/seven/hat on edge
    And a request payload using an application/json empty content template for 9th ordered request on edge
    And the request payload property note is "a straw one" for 9th ordered request on edge
    And the 9th ordered request is executed on edge
    And a 10th ordered POST request to /_edge/nodes/forms-apart-a/mesh on edge
    And a 11th ordered GET request to /@forms-apart-a/forms-apart/main/cloakroom/hook/seven on edge
    When the 10th ordered request is executed on edge
    And the 11th ordered request is executed on edge
    Then the response header x-served-by is "shared-cloakroom@2.0.0" for 9th ordered response on edge
    And the response payload property has.hat is "a straw one" for 9th ordered response on edge
    And the response payload properties for 10th ordered response on edge are:
      | peers[0].enrolled | forms-apart-b |
      | peers[0].merged   | 0             |
    And the response header x-served-by is "shared-cloakroom@1.0.0" for 11th ordered response on edge
    And the response payload properties for 11th ordered response on edge are:
      | has.coat | a green one |
      | has.hat  | undefined   |

  Scenario: What a device stored while it was cut off waits there until a version runs that can read it
    Given a PUT request to /_admin/apps/forms-away/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | shared-cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /forms-away/main/cloakroom/hook/seven/coat
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property note is "a green one" for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/forms-away/scopes/main/components/cloakroom
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload property artifact is "shared-cloakroom@2.0.0" for 3rd ordered request
    And the 3rd ordered request is executed
    And a PUT request to /_edge/nodes/forms-away-a on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | forms-away      |
      | scopes | ["main"]        |
    And the request is executed on edge
    And the appd command is run with 'enrol forms-away forms-away-a --node http://127.0.0.1:8790 --scopes main'
    And a 2nd ordered GET request to /@forms-away-a/forms-away/main/cloakroom/hook/seven on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/forms-away-a/sync on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/forms-away-a/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And the 4th ordered request is executed on edge
    And a 5th ordered PUT request to /@forms-away-a/forms-away/main/cloakroom/hook/seven/hat on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload property note is "a straw one" for 5th ordered request on edge
    And the 5th ordered request is executed on edge
    And a 4th ordered PUT request to /_admin/apps/forms-away/scopes/main/components/cloakroom?force=true
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload property artifact is "shared-cloakroom@1.0.0" for 4th ordered request
    And the 4th ordered request is executed
    And a 6th ordered POST request to /_edge/nodes/forms-away-a/link on edge
    And a request payload using an application/json empty content template for 6th ordered request on edge
    And the request payload properties for 6th ordered request on edge are:
      | up | true |
    And the 6th ordered request is executed on edge
    And a 7th ordered POST request to /_edge/nodes/forms-away-a/sync on edge
    And the 7th ordered request is executed on edge
    And a 5th ordered GET request to /forms-away/main/cloakroom/hook/seven
    And the 5th ordered request is executed
    And a 6th ordered PUT request to /_admin/apps/forms-away/scopes/main/components/cloakroom
    And a request payload using an application/json empty content template for 6th ordered request
    And the request payload property artifact is "shared-cloakroom@2.0.0" for 6th ordered request
    And a 8th ordered POST request to /_edge/nodes/forms-away-a/sync on edge
    And a 7th ordered GET request to /forms-away/main/cloakroom/hook/seven
    When the 6th ordered request is executed
    And the 8th ordered request is executed on edge
    And the 7th ordered request is executed
    Then the response payload property has.hat is "a straw one" for 5th ordered response on edge
    And the response header x-served-by is "shared-cloakroom@1.0.0" for 5th ordered response
    And the response payload properties for 5th ordered response are:
      | has.coat | a green one |
      | has.hat  | undefined   |
    And the response header x-served-by is "shared-cloakroom@2.0.0" for 7th ordered response
    And the response payload properties for 7th ordered response are:
      | has.coat | a green one |
      | has.hat  | a straw one |
