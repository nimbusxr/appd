Feature: What cannot be saved is never said to be
  What a component stores belongs to one of its entities, and can be stored only while that entity
  handles a request. A component that stores something anywhere else has made a mistake that is easily
  made. If it went on, somebody would be told that a thing is kept which is not. So it is ended there,
  whatever language it is written in and wherever it runs: who asked is told that nothing was stored
  and why, and nothing that the component would have done afterwards is done.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |

  Scenario: A component that saves outside an entity is ended, and nothing it does afterwards is done
    Given a PUT request to /_admin/apps/astray-cloud/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.astray.artifact | astray@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /astray-cloud/main/astray/right
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property note is "kept in an entity" for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /astray-cloud/main/astray/wrong
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload property note is "kept nowhere" for 3rd ordered request
    And a 4th ordered GET request to /astray-cloud/main/astray
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 2nd ordered response status code is 201
    And the 3rd ordered response status code is 502
    And the response payload properties for 3rd ordered response are:
      | error.code    | COMPONENT_ERROR                                                                                                    |
      | error.message | nothing is stored outside an entity: "state.put" is there only while an entity of this component handles a request |
    And the response payload properties for 4th ordered response are:
      | all[0] | kept in an entity |
      | all[1] | undefined         |

  Scenario: Nor is it told that there is nothing where it looks in the wrong place
    Given a PUT request to /_admin/apps/astray-reads/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.astray.artifact | astray@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /astray-reads/main/astray/reads
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 502
    And the response payload property error.message is 'nothing is stored outside an entity: "state.get" is there only while an entity of this component handles a request' for 2nd ordered response

  Scenario: On a device that cannot reach the origin it is ended as well
    Given a PUT request to /_admin/apps/astray-device/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.astray.artifact | astray@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/astray-device on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | astray-device   |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/astray-device/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/astray-device/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@astray-device/astray-device/main/astray/right on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload property note is "kept in an entity" for 4th ordered request on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /@astray-device/astray-device/main/astray/wrong on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload property note is "kept nowhere" for 5th ordered request on edge
    And a 6th ordered GET request to /@astray-device/astray-device/main/astray on edge
    When the 5th ordered request is executed on edge
    And the 6th ordered request is executed on edge
    Then the 4th ordered response status code is 201 on edge
    And the 5th ordered response status code is 502 on edge
    And the response payload property error.message is 'nothing is stored outside an entity: "state.put" is there only while an entity of this component handles a request' for 5th ordered response on edge
    And the response payload properties for 6th ordered response on edge are:
      | all[0] | kept in an entity |
      | all[1] | undefined         |

  Scenario: A component that saves something while it starts does not start, and says why
    Given a PUT request to /_admin/apps/astray-starts/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.astray.artifact      | astray@1.0.0 |
      | scopes.main.components.astray.config.starts | wrong        |
    And a 2nd ordered GET request to /_admin/apps/astray-starts/scopes/main/components/astray
    When the request is executed
    And the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | status          | failed                                                                                                             |
      | failure.message | nothing is stored outside an entity: "state.put" is there only while an entity of this component handles a request |
