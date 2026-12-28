Feature: An app runs what it kept of its components only as it was
  A phone compiles a component before it runs it, and that is most of the wait when an app is opened. So the app keeps
  what it compiled, sealed with a key that only the phone has. What is kept is run without being looked at again:
  the app takes it back only for the component it was made of, and only if nobody changed it since. A computer has its key
  in a file and is used by several people, so it does none of this.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |

  @ios
  Scenario: A component that was replaced is not run from what the app kept
    Given a PUT request to /_admin/apps/kept-new/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0    |
      | scopes.main.components.curtain.artifact | curtain@1.0.0  |
      | scopes.main.components.row.artifact     | dominoes@1.0.0 |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | ../examples/omnichannel/ios/build/Hartwell.app |
      | device | iPhone 17                                      |
    And the desk app is opened with the "appd-screen://open?at=${sys:host.url}/kept-new/main/desk/question&edge=8774" link
    And the "Throw it away" button is shown in the desk app
    And the helper command is run with "until http://127.0.0.1:8774/_edge/nodes/kept-new-127-0-0-1-8787 code.kept=3"
    And the desk app is restarted
    And the desk app is opened with the "appd-screen://open?at=${sys:host.url}/kept-new/main/desk/question&edge=8774" link
    And the "Throw it away" button is shown in the desk app
    And the helper command is run with "until http://127.0.0.1:8774/_edge/nodes/kept-new-127-0-0-1-8787 code.again=3"
    And the helper command's output has the following properties:
      | code.ready | 3 |
      | code.again | 3 |
    And a 2nd ordered PUT request to /_admin/apps/kept-new/scopes/main/components/row
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property artifact is "dominoes@2.0.0" for 2nd ordered request
    When the 2nd ordered request is executed
    And the helper command is run with 'until http://127.0.0.1:8774/_edge/nodes/kept-new-127-0-0-1-8787 "components.2=main/row dominoes@2.0.0" code.kept=3'
    Then the helper command's output has the following properties:
      | components[2] | main/row dominoes@2.0.0 |
      | code.ready    | 3                       |
      | code.again    | 2                       |

  @ios
  Scenario: What somebody changed on the phone is not run
    Given a PUT request to /_admin/apps/kept-changed/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.curtain.artifact | curtain@1.0.0 |
    And the request is executed
    And the desk ios app with the following properties:
      | app    | ../examples/omnichannel/ios/build/Hartwell.app |
      | device | iPhone 17                                      |
    And the desk app is opened with the "appd-screen://open?at=${sys:host.url}/kept-changed/main/desk/question&edge=8775" link
    And the "Throw it away" button is shown in the desk app
    And the helper command is run with "until http://127.0.0.1:8775/_edge/nodes/kept-changed-127-0-0-1-8787 code.kept=2"
    And the helper command is run with "changes dev.appd.hartwell Library/Caches/edge/kept-changed-127-0-0-1-8787"
    When the desk app is restarted
    And the desk app is opened with the "appd-screen://open?at=${sys:host.url}/kept-changed/main/desk/question&edge=8775" link
    And the helper command is run with "until http://127.0.0.1:8775/_edge/nodes/kept-changed-127-0-0-1-8787 code.kept=2"
    Then the "Throw it away" button is shown in the desk app
    And the helper command's output has the following properties:
      | code.ready | 2 |
      | code.again | 0 |

  Scenario: A computer that is a device keeps nothing it compiled, and remembers nothing that somebody was told
    Given a PUT request to /_admin/apps/kept-nowhere/composition
    And a request payload using an application/json empty content template
    And the request payload property scopes.main.components.greeter.artifact is "greeter@1.0.0"
    And the request is executed
    And a PUT request to /_edge/nodes/kept-nowhere on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | kept-nowhere    |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/kept-nowhere/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered GET request to /@kept-nowhere/kept-nowhere/main/greeter on edge
    And the request header authorization is "Bearer ada" for 3rd ordered request on edge
    And a 4th ordered GET request to /_edge/nodes/kept-nowhere on edge
    When the 3rd ordered request is executed on edge
    And the 4th ordered request is executed on edge
    Then the response payload property hello is "ada" for 3rd ordered response on edge
    And the response payload properties for 4th ordered response on edge are:
      | components[0] | main/greeter greeter@1.0.0 |
      | code          | null                       |
      | remembers     | null                       |
