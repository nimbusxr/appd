Feature: A small Kubernetes, made of components
  An application of its own (examples/kubernetes) answers what kubectl asks. Behind it each controller
  is a component: it is told what has changed, and does the next thing. Nobody gives an order that has
  to be carried out to its end. Somebody says how things are to be, and they become so, whatever breaks
  down on the way.

  The machines here only say that they run something, as those do with which Kubernetes tests itself.
  A container can answer a second after it was started, and one of the image "hello:crashes" ends
  before it can. What is sent is what kubectl sends.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the watch command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs follow |
      | dir     | ..                                             |
      | timeout | 1m                                             |
    And the delete command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs send |
      | dir     | ..                                           |
      | timeout | 1m                                           |
    And the outage command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |

  Scenario: Somebody asks for three pods, and three run
    Given a PUT request to /_admin/apps/k8s-three/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request is executed
    And a 2nd ordered POST request to /k8s-three/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And a 3rd ordered GET request to /k8s-three/cluster/api/v1/namespaces/default/pods
    When the 2nd ordered request is executed
    And the helper command is run with 'until /k8s-three/cluster/apis/apps/v1/namespaces/default/deployments/hello status.availableReplicas=3'
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 201
    And the helper command's output has the following properties:
      | status.replicas                                    | 3        |
      | status.conditions[?(@.type == 'Available')].status | ["True"] |
    And the response payload properties for 3rd ordered response are:
      | items[*].status.phase | ["Running", "Running", "Running"] |

  Scenario: One of them is deleted, and another comes in its place
    Given a PUT request to /_admin/apps/k8s-replaced/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request is executed
    And a 2nd ordered POST request to /k8s-replaced/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | spec.replicas | 2 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /k8s-replaced/cluster/apis/apps/v1/namespaces/default/deployments/hello status.availableReplicas=2'
    And a 3rd ordered GET request to /k8s-replaced/cluster/api/v1/namespaces/default/pods
    And a 4th ordered GET request to /k8s-replaced/cluster/api/v1/namespaces/default/events?fieldSelector=reason=SuccessfulCreate
    When the delete command is run with 'acceptance/features/examples/kubernetes/delete-one.json'
    And the helper command is run with 'until /k8s-replaced/cluster/api/v1/namespaces/default/events?fieldSelector=reason=SuccessfulCreate items.length=3'
    And the helper command is run with 'until /k8s-replaced/cluster/api/v1/namespaces/default/pods items.length=2 items.0.status.phase=Running items.1.status.phase=Running'
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the delete command's output has the following properties:
      | delete.status | 200 |
    And the response payload properties for 3rd ordered response are:
      | items[*].status.phase | ["Running", "Running"] |
    And the response payload properties for 4th ordered response are:
      | items.length() | 3 |

  Scenario: More are asked for, and those that are missing come
    Given a PUT request to /_admin/apps/k8s-more/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request is executed
    And a 2nd ordered POST request to /k8s-more/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | spec.replicas | 1 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /k8s-more/cluster/apis/apps/v1/namespaces/default/deployments/hello status.availableReplicas=1'
    And a 3rd ordered PATCH request to /k8s-more/cluster/apis/apps/v1/namespaces/default/deployments/hello/scale
    And a request payload using an application/merge-patch+json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | spec.replicas | 3 |
    And a 4th ordered GET request to /k8s-more/cluster/api/v1/namespaces/default/pods
    When the 3rd ordered request is executed
    And the helper command is run with 'until /k8s-more/cluster/apis/apps/v1/namespaces/default/deployments/hello status.availableReplicas=3'
    And the 4th ordered request is executed
    Then the 3rd ordered response status code is 200
    And the response payload properties for 4th ordered response are:
      | items[*].status.phase | ["Running", "Running", "Running"] |

  Scenario: Fewer are asked for, and the others end
    Given a PUT request to /_admin/apps/k8s-fewer/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request is executed
    And a 2nd ordered POST request to /k8s-fewer/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And the helper command is run with 'until /k8s-fewer/cluster/apis/apps/v1/namespaces/default/deployments/hello status.availableReplicas=3'
    And a 3rd ordered PATCH request to /k8s-fewer/cluster/apis/apps/v1/namespaces/default/deployments/hello/scale
    And a request payload using an application/merge-patch+json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | spec.replicas | 1 |
    And a 4th ordered GET request to /k8s-fewer/cluster/api/v1/namespaces/default/events?fieldSelector=reason=SuccessfulDelete
    When the 3rd ordered request is executed
    And the helper command is run with 'until /k8s-fewer/cluster/apis/apps/v1/namespaces/default/deployments/hello status.observedGeneration=2 status.replicas=1'
    And the helper command is run with 'until /k8s-fewer/cluster/api/v1/namespaces/default/pods items.length=1'
    And the 4th ordered request is executed
    Then the helper command's output has the following properties:
      | items[*].status.phase | ["Running"] |
    And the response payload properties for 4th ordered response are:
      | items.length() | 2 |

  Scenario: Two want the last place on a machine, and one of them has it
    Given a PUT request to /_admin/apps/k8s-last/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request payload properties are:
      | scopes.cluster.components.hollow-1.config.pods | 1         |
      | scopes.cluster.components.hollow-2             | undefined |
    And the request is executed
    And a 2nd ordered POST request to /k8s-last/cluster/api/v1/namespaces/default/pods
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | metadata.name   | first                                     |
      | spec.containers | [{ "name": "hello", "image": "hello:1" }] |
    And a 3rd ordered POST request to /k8s-last/cluster/api/v1/namespaces/default/pods
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | metadata.name   | second                                    |
      | spec.containers | [{ "name": "hello", "image": "hello:1" }] |
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the helper command is run with 'until /k8s-last/cluster/api/v1/namespaces/default/pods items.0.status.phase=Running items.1.status.conditions.0.reason=Unschedulable'
    Then the helper command's output has the following properties:
      | items[0].spec.nodeName                | hollow-1                                  |
      | items[1].spec.nodeName                | undefined                                 |
      | items[1].status.phase                 | Pending                                   |
      | items[1].status.conditions[0].message | 0/1 nodes are available: 1 Too many pods. |

  Scenario: The place of one that has gone is given to the one that waits
    Given a PUT request to /_admin/apps/k8s-waits/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request payload properties are:
      | scopes.cluster.components.hollow-1.config.pods | 1         |
      | scopes.cluster.components.hollow-2             | undefined |
    And the request is executed
    And a 2nd ordered POST request to /k8s-waits/cluster/api/v1/namespaces/default/pods
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | metadata.name   | first                                     |
      | spec.containers | [{ "name": "hello", "image": "hello:1" }] |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /k8s-waits/cluster/api/v1/namespaces/default/pods
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | metadata.name   | second                                    |
      | spec.containers | [{ "name": "hello", "image": "hello:1" }] |
    And the 3rd ordered request is executed
    And the helper command is run with 'until /k8s-waits/cluster/api/v1/namespaces/default/pods items.0.status.phase=Running items.1.status.conditions.0.reason=Unschedulable'
    And a 4th ordered DELETE request to /k8s-waits/cluster/api/v1/namespaces/default/pods/first
    When the 4th ordered request is executed
    And the helper command is run with 'until /k8s-waits/cluster/api/v1/namespaces/default/pods/second status.phase=Running'
    Then the helper command's output has the following properties:
      | spec.nodeName | hollow-1 |

  Scenario: A new version comes one pod at a time, and the old one goes one pod at a time
    Given a PUT request to /_admin/apps/k8s-update/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request is executed
    And a 2nd ordered POST request to /k8s-update/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | spec.replicas | 2 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /k8s-update/cluster/apis/apps/v1/namespaces/default/deployments/hello status.availableReplicas=2'
    And a 3rd ordered PATCH request to /k8s-update/cluster/apis/apps/v1/namespaces/default/deployments/hello
    And a request payload using an application/strategic-merge-patch+json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | spec.template.spec.containers | [{ "name": "hello", "image": "hello:2" }] |
    When the 3rd ordered request is executed
    And the helper command is run with 'until /k8s-update/cluster/apis/apps/v1/namespaces/default/deployments/hello status.observedGeneration=2 status.updatedReplicas=2 status.replicas=2 status.availableReplicas=2'
    And the watch command is run with '/k8s-update/cluster/api/v1/namespaces/default/events?watch=1&resourceVersion=1&fieldSelector=reason=ScalingReplicaSet object.message'
    Then the helper command's output has the following properties:
      | status.conditions[?(@.type == 'Progressing')].reason | ["NewReplicaSetAvailable"] |
    And the watch command's output has a line matching ' from 0 to 2, .* from 0 to 1, .* from 2 to 1, .* from 1 to 2, .* from 1 to 0"'

  Scenario: While a new version comes, there are never fewer that can answer than were asked for
    Given a PUT request to /_admin/apps/k8s-answers/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request is executed
    And a 2nd ordered POST request to /k8s-answers/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | spec.replicas | 2 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /k8s-answers/cluster/apis/apps/v1/namespaces/default/deployments/hello status.availableReplicas=2'
    And a 3rd ordered PATCH request to /k8s-answers/cluster/apis/apps/v1/namespaces/default/deployments/hello
    And a request payload using an application/strategic-merge-patch+json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | spec.template.spec.containers | [{ "name": "hello", "image": "hello:2" }] |
    When the 3rd ordered request is executed
    And the helper command is run with 'until /k8s-answers/cluster/apis/apps/v1/namespaces/default/deployments/hello status.observedGeneration=2 status.updatedReplicas=2 status.replicas=2 status.availableReplicas=2'
    And the watch command is run with '/k8s-answers/cluster/apis/apps/v1/namespaces/default/deployments?watch=1&resourceVersion=1 object.status.availableReplicas'
    # How many there were, from the first moment on: once there are two, there are two or three.
    Then the watch command's output has a line matching '"([-01], )*2(, [23])*"'

  Scenario: Somebody goes back to the version before, which is still known
    Given a PUT request to /_admin/apps/k8s-undo/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request is executed
    And a 2nd ordered POST request to /k8s-undo/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | spec.replicas | 1 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /k8s-undo/cluster/apis/apps/v1/namespaces/default/deployments/hello status.availableReplicas=1'
    And a 3rd ordered PATCH request to /k8s-undo/cluster/apis/apps/v1/namespaces/default/deployments/hello
    And a request payload using an application/strategic-merge-patch+json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | spec.template.spec.containers | [{ "name": "hello", "image": "hello:2" }] |
    And the 3rd ordered request is executed
    And the helper command is run with 'until /k8s-undo/cluster/apis/apps/v1/namespaces/default/deployments/hello status.observedGeneration=2 status.updatedReplicas=1 status.replicas=1 status.availableReplicas=1'
    And a 4th ordered PATCH request to /k8s-undo/cluster/apis/apps/v1/namespaces/default/deployments/hello
    And a request payload using an application/json-patch+json payloads/undo.json resource for 4th ordered request
    And a 5th ordered GET request to /k8s-undo/cluster/apis/apps/v1/namespaces/default/replicasets
    When the 4th ordered request is executed
    And the helper command is run with 'until /k8s-undo/cluster/apis/apps/v1/namespaces/default/deployments/hello status.observedGeneration=3 status.updatedReplicas=1 status.replicas=1 status.availableReplicas=1'
    And the 5th ordered request is executed
    Then the helper command's output has the following properties:
      | spec.template.spec.containers[0].image                    | hello:1 |
      | metadata.annotations['deployment.kubernetes.io/revision'] | "3"     |
    # The set of the first version has the pod again: there is no third.
    And the response payload properties for 5th ordered response are:
      | items.length()                                                                           | 2   |
      | items[?(@.spec.template.spec.containers[0].image == 'hello:1')].status.availableReplicas | [1] |

  Scenario: An update that gets nowhere stops, and the version before goes on
    Given a PUT request to /_admin/apps/k8s-stuck/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request is executed
    And a 2nd ordered POST request to /k8s-stuck/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | spec.replicas                | 1 |
      | spec.progressDeadlineSeconds | 2 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /k8s-stuck/cluster/apis/apps/v1/namespaces/default/deployments/hello status.availableReplicas=1'
    And a 3rd ordered PATCH request to /k8s-stuck/cluster/apis/apps/v1/namespaces/default/deployments/hello
    And a request payload using an application/strategic-merge-patch+json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | spec.template.spec.containers | [{ "name": "hello", "image": "hello:crashes" }] |
    When the 3rd ordered request is executed
    And the helper command is run with 'until /k8s-stuck/cluster/apis/apps/v1/namespaces/default/deployments/hello status.observedGeneration=2 status.updatedReplicas=1 status.conditions.1.reason=ProgressDeadlineExceeded'
    Then the helper command's output has the following properties:
      | status.conditions[?(@.type == 'Progressing')].reason | ["ProgressDeadlineExceeded"] |
      | status.updatedReplicas                               | 1                            |
      | status.availableReplicas                             | 1                            |
      | status.conditions[?(@.type == 'Available')].status   | ["True"]                     |

  Scenario: Another version of a controller comes while the cluster runs, and takes back an update that got nowhere
    Given a PUT request to /_admin/apps/k8s-back/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request is executed
    And a 2nd ordered POST request to /k8s-back/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | spec.replicas                | 1 |
      | spec.progressDeadlineSeconds | 2 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /k8s-back/cluster/apis/apps/v1/namespaces/default/deployments/hello status.availableReplicas=1'
    And a 3rd ordered PATCH request to /k8s-back/cluster/apis/apps/v1/namespaces/default/deployments/hello
    And a request payload using an application/strategic-merge-patch+json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | spec.template.spec.containers | [{ "name": "hello", "image": "hello:crashes" }] |
    And the 3rd ordered request is executed
    And the helper command is run with 'until /k8s-back/cluster/apis/apps/v1/namespaces/default/deployments/hello status.observedGeneration=2 status.updatedReplicas=1 status.conditions.1.reason=ProgressDeadlineExceeded'
    And a 4th ordered PUT request to /_admin/apps/k8s-back/scopes/cluster/components/deployments
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | artifact | deployments@1.1.0 |
    And a 5th ordered GET request to /k8s-back/cluster/api/v1/namespaces/default/events?fieldSelector=reason=DeploymentRollback
    When the 4th ordered request is executed
    And the helper command is run with 'until /k8s-back/cluster/apis/apps/v1/namespaces/default/deployments/hello status.observedGeneration=3 status.updatedReplicas=1 status.replicas=1 status.availableReplicas=1'
    And the 5th ordered request is executed
    Then the helper command's output has the following properties:
      | spec.template.spec.containers[0].image | hello:1 |
    And the response payload properties for 5th ordered response are:
      | items[*].message | ["Rolled back deployment \"hello\" to revision 1: revision 2 got nowhere for 2 seconds"] |

  Scenario: A machine that nobody hears from any more gets nothing to answer
    Given a PUT request to /_admin/apps/k8s-silent/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request payload properties are:
      | scopes.cluster.components.hollow-2.config.lease | 8 |
    And the request is executed
    And a 2nd ordered POST request to /k8s-silent/cluster/api/v1/namespaces/default/services
    And a request payload using an application/json payloads/service.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /k8s-silent/cluster/api/v1/namespaces/default/pods
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | metadata        | { "name": "first", "labels": { "app": "hello" } } |
      | spec.nodeName   | hollow-1                                          |
      | spec.containers | [{ "name": "hello", "image": "hello:1" }]         |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /k8s-silent/cluster/api/v1/namespaces/default/pods
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | metadata        | { "name": "second", "labels": { "app": "hello" } } |
      | spec.nodeName   | hollow-2                                           |
      | spec.containers | [{ "name": "hello", "image": "hello:1" }]          |
    And the 4th ordered request is executed
    And the helper command is run with 'until /k8s-silent/cluster/apis/discovery.k8s.io/v1/namespaces/default/endpointslices items.0.endpoints.0.conditions.ready=true items.0.endpoints.1.conditions.ready=true'
    And the helper command is run with 'until /k8s-silent/cluster/api/v1/nodes/hollow-2 metadata.name=hollow-2'
    And a 5th ordered DELETE request to /_admin/apps/k8s-silent/scopes/cluster/components/hollow-2
    And a 6th ordered GET request to /k8s-silent/cluster/api/v1/nodes
    And a 7th ordered GET request to /k8s-silent/cluster/api/v1/namespaces/default/pods/second
    When the 5th ordered request is executed
    And the helper command is run with 'until /k8s-silent/cluster/apis/discovery.k8s.io/v1/namespaces/default/endpointslices items.0.endpoints.1.conditions.ready=false'
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    Then the helper command's output has the following properties:
      | items[0].endpoints[?(@.nodeName == 'hollow-1')].conditions.ready | [true]  |
      | items[0].endpoints[?(@.nodeName == 'hollow-2')].conditions.ready | [false] |
    And the response payload properties for 6th ordered response are:
      | items[?(@.metadata.name == 'hollow-1')].status.conditions[?(@.type == 'Ready')].status | ["True"]    |
      | items[?(@.metadata.name == 'hollow-2')].status.conditions[?(@.type == 'Ready')].status | ["Unknown"] |
    # Nobody knows whether it still runs. So it is not said to have ended.
    And the response payload property status.phase is "Running" for 7th ordered response

  Scenario: A pod says itself for how long it stays with a machine that is away
    Given a PUT request to /_admin/apps/k8s-leaves/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request payload properties are:
      | scopes.cluster.components.hollow-1              | undefined |
      | scopes.cluster.components.hollow-2.config.lease | 8         |
    And the request is executed
    And a 2nd ordered POST request to /k8s-leaves/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | spec.replicas                  | 1                                                                                                                  |
      | spec.template.spec.tolerations | [{ "key": "node.kubernetes.io/unreachable", "operator": "Exists", "effect": "NoExecute", "tolerationSeconds": 1 }] |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /k8s-leaves/cluster/api/v1/namespaces/default/pods?fieldSelector=spec.nodeName=hollow-2 items.0.status.phase=Running'
    And a 3rd ordered PUT request to /_admin/apps/k8s-leaves/composition
    And a request payload using an application/json compositions/hollow.json resource for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | scopes.cluster.components.hollow-2 | undefined |
    And a 4th ordered GET request to /k8s-leaves/cluster/api/v1/namespaces/default/events?fieldSelector=reason=TaintManagerEviction
    # The one machine is heard no more, and another is there.
    When the 3rd ordered request is executed
    And the helper command is run with 'until /k8s-leaves/cluster/api/v1/namespaces/default/pods?fieldSelector=spec.nodeName=hollow-1 items.0.status.phase=Running'
    And the 4th ordered request is executed
    Then the 3rd ordered response status code is 200
    And the helper command's output has the following properties:
      | items[*].status.phase | ["Running"] |
    And the response payload properties for 4th ordered response are:
      | items.length() | 1 |

  Scenario: What a deployment had goes with it
    Given a PUT request to /_admin/apps/k8s-deleted/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request is executed
    And a 2nd ordered POST request to /k8s-deleted/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | spec.replicas | 2 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /k8s-deleted/cluster/apis/apps/v1/namespaces/default/deployments/hello status.availableReplicas=2'
    And a 3rd ordered DELETE request to /k8s-deleted/cluster/apis/apps/v1/namespaces/default/deployments/hello
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | propagationPolicy | Background |
    And a 4th ordered GET request to /k8s-deleted/cluster/apis/apps/v1/namespaces/default/deployments
    And a 5th ordered GET request to /k8s-deleted/cluster/apis/apps/v1/namespaces/default/replicasets
    When the 3rd ordered request is executed
    And the helper command is run with 'until /k8s-deleted/cluster/api/v1/namespaces/default/pods items.length=0'
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the response payload property items is '[]' for 4th ordered response
    And the response payload property items is '[]' for 5th ordered response
    And the helper command's output has the following properties:
      | items | [] |

  @isolated
  Scenario: The host dies in the middle of an update, and the update goes on
    Given the own-cloud command is run with "k8s-killed --process examples/kubernetes/components"
    And a PUT request to /_admin/apps/k8s-killed/composition
    And a request payload using an application/json compositions/hollow.json resource
    And the request is executed
    And a 2nd ordered POST request to /k8s-killed/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | spec.replicas | 2 |
    And the 2nd ordered request is executed
    And the helper command is run with 'until /k8s-killed/cluster/apis/apps/v1/namespaces/default/deployments/hello status.availableReplicas=2'
    And a 3rd ordered GET request to /k8s-killed/cluster/api/v1/namespaces/default/pods
    When the outage command is run with 'interrupt acceptance/features/examples/kubernetes/interrupt-update.json --then /k8s-killed/cluster/apis/apps/v1/namespaces/default/deployments/hello:status.updatedReplicas=1'
    And the helper command is run with 'until /k8s-killed/cluster/api/v1/namespaces/default/pods items.length=2 items.0.spec.containers.0.image=hello:2 items.1.spec.containers.0.image=hello:2 --within 120'
    And the helper command is run with 'until /k8s-killed/cluster/apis/apps/v1/namespaces/default/deployments/hello status.observedGeneration=2 status.updatedReplicas=2 status.replicas=2 status.availableReplicas=2 --within 120'
    And the 3rd ordered request is executed
    Then the outage command's output has the following properties:
      | interrupted.status | 200  |
      | killed             | true |
      | restarted          | true |
    And the helper command's output has the following properties:
      | status.conditions[?(@.type == 'Progressing')].reason | ["NewReplicaSetAvailable"] |
    And the response payload properties for 3rd ordered response are:
      | items[*].spec.containers[0].image | ["hello:2", "hello:2"] |

  Scenario: A name that is taken is not given a second time
    Given a PUT request to /_admin/apps/k8s-taken/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.cluster.components.api.artifact | api@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /k8s-taken/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /k8s-taken/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 3rd ordered request
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 409
    And the response payload properties for 3rd ordered response are:
      | kind    | Status                                  |
      | reason  | AlreadyExists                           |
      | message | deployments.apps "hello" already exists |

  Scenario: Whoever changes a version that is not the last one is told so
    Given a PUT request to /_admin/apps/k8s-older/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.cluster.components.api.artifact | api@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /k8s-older/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /k8s-older/cluster/apis/apps/v1/namespaces/default/deployments/hello
    And a request payload using an application/json payloads/deployment.json resource for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | metadata.resourceVersion | "1" |
      | spec.replicas            | 7   |
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 409
    And the response payload properties for 3rd ordered response are:
      | reason  | Conflict                                                                                                                                               |
      | message | Operation cannot be fulfilled on deployments.apps "hello": the object has been modified; please apply your changes to the latest version and try again |

  Scenario: A deployment that would not find its own pods is refused
    Given a PUT request to /_admin/apps/k8s-invalid/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.cluster.components.api.artifact | api@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /k8s-invalid/cluster/apis/apps/v1/namespaces/default/deployments
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | spec.template.metadata.labels.app | other |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 422
    And the response payload properties for 2nd ordered response are:
      | reason                  | Invalid                           |
      | details.causes[*].field | ["spec.template.metadata.labels"] |

  Scenario: A word that does not exist is refused, and named
    Given a PUT request to /_admin/apps/k8s-unknown/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.cluster.components.api.artifact | api@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /k8s-unknown/cluster/apis/apps/v1/namespaces/default/deployments?fieldValidation=Strict
    And a request payload using an application/json payloads/deployment.json resource for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | spec.replcas | 3 |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 400
    And the response payload properties for 2nd ordered response are:
      | reason  | BadRequest                                                                                                        |
      | message | Deployment in version "v1" cannot be handled as a Deployment: strict decoding error: unknown field "spec.replcas" |

  # Such as the server of a building had while its line was cut, and it counted by itself.
  Scenario: Whoever knows a version that this cluster never had is told to ask for everything again
    Given a PUT request to /_admin/apps/k8s-elsewhere/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.cluster.components.api.artifact | api@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /k8s-elsewhere/cluster/api/v1/namespaces?watch=1&resourceVersion=3000001
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 410
    And the response payload properties for 2nd ordered response are:
      | reason | Expired |
