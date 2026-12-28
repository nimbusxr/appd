# demo: [card 1.7s solid]
# demo: [card 3.7s solid] A control plane, made of components
@docs @kubernetes
Feature: A control plane, made of components, as a video
  A small Kubernetes (examples/kubernetes) is an application like any other. The ordinary kubectl talks to it, and it starts real containers.
  What looks after a rollout is one component, and it is replaced while a rollout is stuck.

  Scenario: A rollout gets stuck, and what looks after rollouts is replaced meanwhile
    # demo: [cut]
    Given the kubectl command with the following properties:
      | command        | kubectl                          |
      | dir            | ..                               |
      | env.KUBECONFIG | .data/kubernetes-8777/kubeconfig |
      | timeout        | 1m                               |
    And the until command with the following properties:
      | command      | mise exec -- node acceptance/helper.mjs until |
      | dir          | ..                                            |
      | env.APPD_URL | http://127.0.0.1:8777                         |
      | timeout      | 2m                                            |
    And the appd command with the following properties:
      | command      | appd                  |
      | dir          | ..                    |
      | env.APPD_URL | http://127.0.0.1:8777 |
      | timeout      | 2m                    |
    And the kubectl command is run with "patch deployment hello --patch-file /dev/stdin" and the input:
      """
      { "spec": { "progressDeadlineSeconds": 10 } }
      """
    And the kubectl command's exit code is 0
    And the hello web app with the following properties:
      | url          | http://localhost:8080 |
      | viewport     | 900x560               |
      | color scheme | dark                  |
    And the "/" page is opened
    And the page shows "answered, with version 1"

    # demo: [voice 5.2s] [action] [show terminal] This is plain old kubectl, and those are real containers.
    When the kubectl command is run with "get pods"

    # demo: [voice 6.6s] [show browser] [pause 3s] But what's answering isn't Kubernetes. It's an app we built on appd, out of a handful of components.
    Then the page shows "answered, with version 1"

    # demo: [voice 2.9s] [show terminal] A rollout works just like you'd expect.
    When the kubectl command is run with "set image deployment/hello hello=hello:2"

    # demo: [voice 3.5s] [show browser] [pause 3s] Every request gets an answer the whole way through.
    Then within 40s the page shows "answered, with version 2"
    # demo: [3.7s]
    And the page shows "Requests that were not answered: none"

    # demo: [cut]
    And the kubectl command is run with "rollout status deployment/hello"
    And the until command is run with "/kubernetes/cluster/api/v1/namespaces/default/pods items.length=3"

    # demo: [voice 6.3s] [6.5s] [action] [show terminal] Now for a bad day. Version three is broken, and the rollout's stuck halfway.
    When the kubectl command is run with "set image deployment/hello hello=hello:3"
    # demo: [cut]
    And the until command is run with "/kubernetes/cluster/api/v1/namespaces/default/events?fieldSelector=reason=BackOff items.length>0"
    # demo: [action]
    And the kubectl command is run with "get pods"

    # demo: [voice 7.8s] [8.0s] So here's something you wouldn't normally dare. In the middle of that, we replace the very component that runs rollouts.
    And the appd command is run with "replace kubernetes cluster deployments 1.1.0"

    # demo: [cut]
    And the until command is run with "/kubernetes/cluster/api/v1/namespaces/default/events?fieldSelector=reason=DeploymentRollback items.length=1"

    # demo: [voice 6.1s] [action] The new one picks up where the old one was, sees the mess, and rolls it back by itself.
    And the kubectl command is run with "events --for deployment/hello --types=Warning"
    Then the kubectl command's output contains 'Rolled back deployment "hello"'

    # demo: [voice 9.1s] [9.3s] [show browser] Not one request went unanswered. If you can swap the brain of a control plane in the middle of a rollout, think of what you can do with your app.
    And the page shows "Requests that were not answered: none"

    # demo: [cut]
    And the page shows "answers so far"
