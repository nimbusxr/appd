Feature: What somebody changed is on their device with the answer
  While the origin can be reached a device passes on what people do, and it is done there. If the
  connection goes right after that, the device answers by itself, and whoever made the change
  sees it all the same: what the change wrote came along with its answer, and so did what the
  screen behind it was made of. Nobody has to wait until the device has caught up.

  In every scenario but the last the origin does what people ask for, and is too busy whenever a
  device wants to catch up with it. So what a device has can only have come with an answer.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  Scenario: The connection goes right after a change, and the device shows it
    Given a PUT request to /_admin/apps/after-cut/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/after-cut on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | http://127.0.0.1:8445 |
      | app    | after-cut             |
    And the request is executed on edge
    And the helper command is run with 'until ${sys:edge.url}/_edge/nodes/after-cut generation=1'
    And a 2nd ordered PUT request to /@after-cut/after-cut/main/cloakroom/hook/ada/coat on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload property note is "the red one" for 2nd ordered request on edge
    And a 3rd ordered POST request to /_edge/nodes/after-cut/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And a 4th ordered GET request to /@after-cut/after-cut/main/cloakroom/hook/ada on edge
    When the 2nd ordered request is executed on edge
    And the 3rd ordered request is executed on edge
    And the 4th ordered request is executed on edge
    Then the 2nd ordered response status code is 201 on edge
    And the response payload property has.coat is "the red one" for 2nd ordered response on edge
    And the response header x-appd-copies is missing for 2nd ordered response on edge
    And the response payload property has.coat is "the red one" for 4th ordered response on edge
    And the response header x-appd-offline is '"true"' for 4th ordered response on edge

  Scenario: What the screen behind the change was made of is there as well
    Given a PUT request to /_admin/apps/after-screen/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /after-screen/main/cloakroom/hook/grace/hat
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property note is "left by grace" for 2nd ordered request
    And the 2nd ordered request is executed
    And a PUT request to /_edge/nodes/after-screen on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | http://127.0.0.1:8445 |
      | app    | after-screen          |
    And the request is executed on edge
    And the helper command is run with 'until ${sys:edge.url}/_edge/nodes/after-screen generation=1'
    And a 2nd ordered PUT request to /@after-screen/after-screen/main/cloakroom/hook/ada/coat on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload property note is "the red one" for 2nd ordered request on edge
    And the request header x-then is "cloakroom/hook/grace" for 2nd ordered request on edge
    And a 3rd ordered POST request to /_edge/nodes/after-screen/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And a 4th ordered GET request to /@after-screen/after-screen/main/cloakroom/hook/grace on edge
    When the 2nd ordered request is executed on edge
    And the 3rd ordered request is executed on edge
    And the 4th ordered request is executed on edge
    Then the 2nd ordered response status code is 201 on edge
    And the response payload property then.has.hat is "left by grace" for 2nd ordered response on edge
    And the response payload property has.hat is "left by grace" for 4th ordered response on edge

  Scenario: What was tapped in quick succession and went out in one request is all there
    An answer has as much of the list as was done within half a second, and an app sends the rest once more.
    Given a PUT request to /_admin/apps/after-taps/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/after-taps on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | http://127.0.0.1:8445 |
      | app    | after-taps            |
    And the request is executed on edge
    And the helper command is run with 'until ${sys:edge.url}/_edge/nodes/after-taps generation=1'
    And a 2nd ordered POST request to /@after-taps/after-taps/_together on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | scope | main                                                                                                                                                                                                       |
      | asks  | [{"key":"first","method":"PUT","path":"/cloakroom/hook/ada/coat","body":"{\"note\":\"the red one\"}"},{"key":"second","method":"PUT","path":"/cloakroom/hook/grace/hat","body":"{\"note\":\"of straw\"}"}] |
    And a 3rd ordered POST request to /@after-taps/after-taps/_together on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | scope | main                                                                                                                                                                                                       |
      | asks  | [{"key":"first","method":"PUT","path":"/cloakroom/hook/ada/coat","body":"{\"note\":\"the red one\"}"},{"key":"second","method":"PUT","path":"/cloakroom/hook/grace/hat","body":"{\"note\":\"of straw\"}"}] |
    And a 4th ordered POST request to /_edge/nodes/after-taps/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And a 5th ordered GET request to /@after-taps/after-taps/main/cloakroom/hook/ada on edge
    And a 6th ordered GET request to /@after-taps/after-taps/main/cloakroom/hook/grace on edge
    When the 2nd ordered request is executed on edge
    And the 3rd ordered request is executed on edge
    And the 4th ordered request is executed on edge
    And the 5th ordered request is executed on edge
    And the 6th ordered request is executed on edge
    Then the 3rd ordered response status code is 200 on edge
    And the response payload properties for 3rd ordered response on edge are:
      | answers[0].status | 201 |
      | answers[1].status | 201 |
    And the response payload property has.coat is "the red one" for 5th ordered response on edge
    And the response payload property has.hat is "of straw" for 6th ordered response on edge

  Scenario: The way out of a building goes right after a change, and the machine in it shows that to whoever asks there
    Given a PUT request to /_admin/apps/after-way-out/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/after-way-out-box on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | http://127.0.0.1:8445 |
      | app    | after-way-out         |
      | scopes | ["main"]              |
    And the request is executed on edge
    And a 2nd ordered PUT request to /_edge/nodes/after-way-out-hand on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | origin | http://127.0.0.1:8445                       |
      | app    | after-way-out                               |
      | scopes | ["main"]                                    |
      | first  | ["${sys:edge.url}/_mesh/after-way-out-box"] |
    And the 2nd ordered request is executed on edge
    And the appd command is run with 'enrol after-way-out after-way-out-box --node ${sys:edge.url} --scopes main'
    And the appd command is run with 'enrol after-way-out after-way-out-hand --node ${sys:edge.url} --scopes main'
    And the helper command is run with 'until ${sys:edge.url}/_edge/nodes/after-way-out-box generation=1'
    And the helper command is run with 'until ${sys:edge.url}/_edge/nodes/after-way-out-hand generation=1 first.0.asked=true'
    And a 3rd ordered PUT request to /@after-way-out-hand/after-way-out/main/cloakroom/hook/ada/coat on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload property note is "the red one" for 3rd ordered request on edge
    And a 4th ordered POST request to /_edge/nodes/after-way-out-box/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | false |
    And a 5th ordered POST request to /_edge/nodes/after-way-out-hand/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | false |
    And a 6th ordered GET request to /@after-way-out-hand/after-way-out/main/cloakroom/hook/ada on edge
    When the 3rd ordered request is executed on edge
    And the 4th ordered request is executed on edge
    And the 5th ordered request is executed on edge
    And the 6th ordered request is executed on edge
    Then the 3rd ordered response status code is 201 on edge
    And the response payload property has.coat is "the red one" for 6th ordered response on edge
    And the response header x-appd-offline is missing for 6th ordered response on edge

  Scenario: Somebody walks out of reach of the machine right after a change that it had passed on, and their handheld shows it
    Given a PUT request to /_admin/apps/after-walk/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/after-walk-box on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | http://127.0.0.1:8445 |
      | app    | after-walk            |
      | scopes | ["main"]              |
    And the request is executed on edge
    And a 2nd ordered PUT request to /_edge/nodes/after-walk-hand on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | origin | http://127.0.0.1:8445                    |
      | app    | after-walk                               |
      | scopes | ["main"]                                 |
      | first  | ["${sys:edge.url}/_mesh/after-walk-box"] |
    And the 2nd ordered request is executed on edge
    And the appd command is run with 'enrol after-walk after-walk-box --node ${sys:edge.url} --scopes main'
    And the appd command is run with 'enrol after-walk after-walk-hand --node ${sys:edge.url} --scopes main'
    And the helper command is run with 'until ${sys:edge.url}/_edge/nodes/after-walk-box generation=1'
    And the helper command is run with 'until ${sys:edge.url}/_edge/nodes/after-walk-hand generation=1 first.0.asked=true'
    And a 3rd ordered PUT request to /@after-walk-hand/after-walk/main/cloakroom/hook/ada/coat on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload property note is "the red one" for 3rd ordered request on edge
    And a 4th ordered POST request to /_edge/nodes/after-walk-hand/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up    | false |
      | apart | true  |
    And a 5th ordered GET request to /@after-walk-hand/after-walk/main/cloakroom/hook/ada on edge
    When the 3rd ordered request is executed on edge
    And the 4th ordered request is executed on edge
    And the 5th ordered request is executed on edge
    Then the 3rd ordered response status code is 201 on edge
    And the response payload property has.coat is "the red one" for 5th ordered response on edge
    And the response payload properties for 4th ordered response on edge are:
      | first[0].asked | false |

  Scenario: Whoever has not signed what they ask as a device is given an answer, and nothing else
    Given a PUT request to /_admin/apps/after-nobody/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cloakroom.artifact | cloakroom@1.0.0 |
    And the request is executed
    And a 2nd ordered PUT request to /after-nobody/main/cloakroom/hook/ada/coat
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property note is "the red one" for 2nd ordered request
    And the request header x-appd-copies is "own" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response header x-appd-copies is missing for 2nd ordered response
    And the response payload property has.coat is "the red one" for 2nd ordered response
