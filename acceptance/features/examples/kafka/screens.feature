@kafka
Feature: Level says on its screens what is missing, what was refused and what was not done
  Somebody who looks at a screen takes what is there for all there is, and what they pressed for done. So where
  something is missing it is said there, and where something was not done it is said where they pressed.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the ways fault proxy with the following properties:
      | url | ${sys:kafka.ways} |

  Scenario: While a broker is gone its messages are missed, and the others are there
    Given a PUT request to /_admin/apps/level-screen-gone/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-screen-gone/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | gone-on-a-screen |
      | partitions | 2                |
      | copies     | 1                |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-screen-gone/main/clusters/direct/topics/gone-on-a-screen/messages
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | messages              | [{}, {}] |
      | messages[0].partition | 0        |
      | messages[0].key       | loan-7   |
      | messages[1].partition | 1        |
      | messages[1].key       | loan-7   |
    And the 3rd ordered request is executed
    And the level web app with the following properties:
      | url | ${sys:host.url}/level-screen-gone/main |
    And the screen-gone-2 connection is cut off
    When the "/console/cluster/screen-gone/topic/gone-on-a-screen" page is opened
    Then the page shows "loan-7"
    And the page shows "are not here"
    And the page shows "kafka.localhost:19318"

  @waits
  Scenario: When all of Kafka goes away, what was seen last stays on the screen, with from when it is
    Given a PUT request to /_admin/apps/level-screen-away/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-screen-away/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | away-on-a-screen |
      | partitions | 1                |
      | copies     | 1                |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-screen-away/main/clusters/direct/topics/away-on-a-screen/messages
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | messages        | [{}]   |
      | messages[0].key | loan-8 |
    And the 3rd ordered request is executed
    And the helper command is run with 'until /level-screen-away/main/clusters/screen-away/topics/away-on-a-screen last>0 --within 150'
    And the level web app with the following properties:
      | url | ${sys:host.url}/level-screen-away/main |
    And the "/console/cluster/screen-away/topics" page is opened
    When the screen-away-1 connection is cut off
    And the screen-away-2 connection is cut off
    Then within 30s the page shows "Kafka cannot be asked now"
    And the page shows "What is below was last seen"
    And the page shows "away-on-a-screen"

  Scenario: What a team does not allow is said before anybody presses, and cannot be pressed
    Given a PUT request to /_admin/apps/level-screen-refused/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-screen-refused/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | kept.on-a-screen |
      | partitions | 1                |
      | copies     | 1                |
    And the 2nd ordered request is executed
    And the level web app with the following properties:
      | url | ${sys:host.url}/level-screen-refused/main |
    When the "/console/cluster/direct/topic/kept.on-a-screen/delete" page is opened
    Then the page shows "Topics of the records team are emptied and deleted by the records team only"
    And the page shows "So this is not done."
    And within 1s the "Delete" button is not shown

  Scenario: Whoever was second is told so where they pressed, and what they typed is still there
    Given a PUT request to /_admin/apps/level-screen-second/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And the level web app with the following properties:
      | url | ${sys:host.url}/level-screen-second/main |
    And the "/console/cluster/direct/topics/create" page is opened
    And the "Name" field is filled with "taken-on-a-screen"
    And the "Partitions" field is filled with '"3"'
    And the "Create" button is enabled
    And a 2nd ordered POST request to /level-screen-second/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | taken-on-a-screen |
      | partitions | 1                 |
      | copies     | 1                 |
    And the 2nd ordered request is executed
    When the "Create" button is clicked
    Then the page shows "already"
    And the "Name" field has the value "taken-on-a-screen"
    And the "Partitions" field has the value '"3"'

  Scenario: What was done only in part is not shown as done, nor as if nothing had been
    Given a PUT request to /_admin/apps/level-screen-half/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-screen-half/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | half-on-a-screen |
      | partitions | 2                |
      | copies     | 1                |
    And the 2nd ordered request is executed
    And the screen-half-2 connection hangs
    And a 3rd ordered POST request to /level-screen-half/main/clusters/screen-half/topics/half-on-a-screen/messages
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | messages              | [{}, {}] |
      | messages[0].partition | 0        |
      | messages[0].key       | loan-7   |
      | messages[1].partition | 1        |
      | messages[1].key       | loan-7   |
    And the 3rd ordered request is executed
    And the level web app with the following properties:
      | url | ${sys:host.url}/level-screen-half/main |
    When the "/console/cluster/screen-half/changes" page is opened
    Then the page shows "half-on-a-screen"
    And the page shows "Done only in part"

  Scenario: Failed messages that are corrected and sent back are not counted any more, without a reload
    Given a PUT request to /_admin/apps/level-screen-back/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered POST request to /level-screen-back/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | back-on-a-screen |
      | partitions | 1                |
      | copies     | 1                |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-screen-back/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | name       | back-on-a-screen.dlt |
      | partitions | 1                    |
      | copies     | 1                    |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /level-screen-back/main/clusters/direct/topics/back-on-a-screen.dlt/messages
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | messages                     | [{ "headers": [{}, {}] }, { "headers": [{}, {}] }] |
      | messages[0].key              | loan-1                                             |
      | messages[0].value            | "{"loan":1,"days":0}"                              |
      | messages[0].headers[0].name  | error                                              |
      | messages[0].headers[0].value | loan 1 was never stamped                           |
      | messages[0].headers[1].name  | original-topic                                     |
      | messages[0].headers[1].value | back-on-a-screen                                   |
      | messages[1].key              | loan-2                                             |
      | messages[1].value            | "{"loan":2,"days":0}"                              |
      | messages[1].headers[0].name  | error                                              |
      | messages[1].headers[0].value | loan 2 was never stamped                           |
      | messages[1].headers[1].name  | original-topic                                     |
      | messages[1].headers[1].value | back-on-a-screen                                   |
    And the 4th ordered request is executed
    And the level web app with the following properties:
      | url | ${sys:host.url}/level-screen-back/main |
    And the "/console/cluster/direct/failed" page is opened
    And the "loan … was never stamped" element is clicked
    And the page shows "2 messages not dealt with"
    And the "Send back" link is clicked
    And the "With one field corrected" button is clicked
    And the "Field" field is filled with "days"
    And the "Its value" field is filled with '"14"'
    And the "Send back" button is clicked
    And the page shows "messages sent"
    When the "Look at what failed" link is clicked
    Then the page shows "All of them are dealt with"
    And the page does not show "2 messages not dealt with"

  Scenario: Whoever has to agree to an access rule reads which rule it is and why it is wanted
    Given a PUT request to /_admin/apps/level-screen-agrees/composition
    And a request payload using an application/json compositions/level.json resource
    And the request payload properties are:
      | scopes.main.components.acls                  | kafka-acls@1.0.0                                                                                                                                                                                         |
      | scopes.main.components.acls-screen           | kafka-acls-screen@1.0.0                                                                                                                                                                                  |
      | scopes.main.components.people                | { "artifact": "kafka-people@1.0.0", "config": { "people": { "dana": { "name": "Dana", "key": "key-dana-5b1e" }, "ines": { "name": "Ines", "groups": ["platform"], "password": "ines-agrees-77c0" } } } } |
      | scopes.main.components.people-screen         | kafka-people-screen@1.0.0                                                                                                                                                                                |
      | scopes.main.components.second-person         | { "artifact": "kafka-protects@1.0.0", "config": { "what": ["acls.*"], "agree": "platform", "says": "A second person has to agree to who may do what" } }                                                 |
      | scopes.main.components.console.config.signIn | sign-in                                                                                                                                                                                                  |
    And the request is executed
    And a 2nd ordered POST request to /level-screen-agrees/main/clusters/direct/acls
    And the request header authorization is 'Bearer key-dana-5b1e' for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | acls    | [{ "who": "User:agreed-on-a-screen", "may": true, "what": "read", "kind": "topic", "name": "agreed-on.", "match": "prefix", "from": "*" }] |
      | because | The loans are counted from now on                                                                                                          |
    And the 2nd ordered request is executed
    And the level web app with the following properties:
      | url | ${sys:host.url}/level-screen-agrees/main |
    And the "/console/cluster/direct/changes" page is opened
    And the "Name" field is filled with "ines"
    And the "Password" field is filled with "ines-agrees-77c0"
    And the "Sign in" button is clicked
    And the "User:agreed-on-a-screen" element is clicked
    And the page shows "may read topics that begin with agreed-on."
    And the page shows "The loans are counted from now on"
    When the "Agree" button is clicked
    Then the page shows "Done"

  # Topics are looked through by their names, and an answer has what was found in a second and a half: these come first.
  @compilers
  Scenario: Whoever has a customer on the line reads what became of an order, from the number on its confirmation
    Given the appd command is run with 'publish examples/kafka/extensions/order-story'
    And a PUT request to /_admin/apps/level-screen-story/composition
    And a request payload using an application/json compositions/level.json resource
    And the request payload properties are:
      | scopes.main.components.order-story | kafka-order-story@1.1.0 |
    And the request is executed
    And a 2nd ordered POST request to /level-screen-story/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | name       | a-shop.payment |
      | partitions | 2              |
      | copies     | 1              |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /level-screen-story/main/clusters/direct/topics
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | name       | a-shop.order |
      | partitions | 2            |
      | copies     | 1            |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /level-screen-story/main/clusters/direct/topics/a-shop.payment/messages
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | messages                     | [{ "headers": [{}, {}] }]                                         |
      | messages[0].key              | HW-61803                                                          |
      | messages[0].value            | "{"order":"HW-61803","amount":3218,"refunded":0,"method":"card"}" |
      | messages[0].headers[0].name  | id                                                                |
      | messages[0].headers[0].value | 61803-paid                                                        |
      | messages[0].headers[1].name  | type                                                              |
      | messages[0].headers[1].value | payment.captured                                                  |
    And the 4th ordered request is executed
    And a 5th ordered POST request to /level-screen-story/main/clusters/direct/topics/a-shop.order/messages
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | messages                     | [{ "headers": [{}, {}] }, { "headers": [{}, {}] }, { "headers": [{}, {}] }] |
      | messages[0].key              | HW-61803                                                                    |
      | messages[0].value            | "{"order":"HW-61803","status":"shipped"}"                                   |
      | messages[0].headers[0].name  | id                                                                          |
      | messages[0].headers[0].value | 61803-shipped                                                               |
      | messages[0].headers[1].name  | type                                                                        |
      | messages[0].headers[1].value | order.shipped                                                               |
      | messages[1].key              | HW-61803                                                                    |
      | messages[1].value            | "{"order":"HW-61803","status":"shipped"}"                                   |
      | messages[1].headers[0].name  | id                                                                          |
      | messages[1].headers[0].value | 61803-shipped                                                               |
      | messages[1].headers[1].name  | type                                                                        |
      | messages[1].headers[1].value | order.shipped                                                               |
      | messages[2].key              | HW-61803                                                                    |
      | messages[2].value            | "{"order":"HW-61803","status":"left-with-a-neighbour"}"                     |
      | messages[2].headers[0].name  | id                                                                          |
      | messages[2].headers[0].value | 61803-neighbour                                                             |
      | messages[2].headers[1].name  | type                                                                        |
      | messages[2].headers[1].value | order.left-with-a-neighbour                                                 |
    And the 5th ordered request is executed
    And a 6th ordered GET request to /level-screen-story/main/clusters/direct/orders/story?order=hw-61803
    And the level web app with the following properties:
      | url | ${sys:host.url}/level-screen-story/main |
    When the "/console/cluster/direct/order/order=HW-61803" page is opened
    And the 6th ordered request is executed
    Then the page shows "$32.18 by card"
    And the page shows "On its way to the customer"
    And the page shows "order.left-with-a-neighbour"
    And the response payload properties for 6th ordered response are:
      | rows.length()       | 3                           |
      | rows[0].cells[1].is | Paid                        |
      | rows[1].cells[1].is | Shipped                     |
      | rows[2].cells[1]    | order.left-with-a-neighbour |
