Feature: Whoever is let in has their screen with the answer that let them in
  An app that lets somebody in has to show them what is there for them. It asks for that with the same request, and says which
  property of the answer has their session: there is one round trip to wait for, and not two.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |

  Scenario: The answer brings the screen of whoever they are from then on, not of whoever asked
    Given a PUT request to /_admin/apps/letin-ada/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.toll.artifact    | toll@1.0.0    |
      | scopes.main.components.greeter.artifact | greeter@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /letin-ada/main/passes
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property came.said.name is "ada" for 2nd ordered request
    And the request header authorization is "Bearer grace" for 2nd ordered request
    And the request header x-then-as is "name desk/bridge" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | answer.name                                                      | ada         |
      | then.who                                                         | ada         |
      | then.screen.name                                                 | bridge      |
      | then.panels[0].blocks[0].blocks[0].column.children[0].text.value | Here is ada |

  Scenario: Whoever has a session that the application does not accept sees what anybody sees
    Given a PUT request to /_admin/apps/letin-stranger/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0   |
      | scopes.main.components.toll.artifact           | toll@1.0.0    |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0 |
      | scopes.main.components.greeter.config.visitors | true          |
    And the request is executed
    And a 2nd ordered POST request to /letin-stranger/main/passes
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property came.said.name is "stranger" for 2nd ordered request
    And the request header authorization is "Bearer grace" for 2nd ordered request
    And the request header x-then-as is "name desk/bridge" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload property then.who is null for 2nd ordered response
    And the response payload property then.session.token matches ^visitor-.+$ for 2nd ordered response

  Scenario: Where nobody is let in the refusal comes alone
    Given a PUT request to /_admin/apps/letin-nobody/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.toll.artifact    | toll@1.0.0    |
      | scopes.main.components.greeter.artifact | greeter@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /letin-nobody/main/passes
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property came.said.name is '""' for 2nd ordered request
    And the request header authorization is "Bearer grace" for 2nd ordered request
    And the request header x-then-as is "name desk/bridge" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 422
    And the response payload properties for 2nd ordered response are:
      | error.message | That is no pass |
      | then          | undefined       |

  Scenario: It comes through a machine that carries the application as well
    Given a PUT request to /_admin/apps/letin-machine/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact    | shell@1.0.0   |
      | scopes.main.components.toll.artifact    | toll@1.0.0    |
      | scopes.main.components.greeter.artifact | greeter@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/letin-machine on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | letin-machine   |
    And the request is executed on edge
    And a 2nd ordered POST request to /@letin-machine/letin-machine/main/passes on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload property came.said.name is "ada" for 2nd ordered request on edge
    And the request header authorization is "Bearer grace" for 2nd ordered request on edge
    And the request header x-then-as is "name desk/bridge" for 2nd ordered request on edge
    When the 2nd ordered request is executed on edge
    Then the 2nd ordered response status code is 200 on edge
    And the response payload properties for 2nd ordered response on edge are:
      | answer.name | ada |
      | then.who    | ada |
