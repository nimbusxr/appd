# demo: [card 1.7s solid]
# demo: [card 3s solid] A server is lost
@docs @servers
Feature: A server is lost, as a video
  The library runs on two servers in two places, with a bucket that has what they keep. One of them loses its power while Ada has a book open. The
  other takes over what it looked after. Then both get a new version of appd, one after the other.

  Scenario: A server is lost while somebody keeps a book longer, and then appd itself is replaced
    # demo: [cut]
    Given the appd command with the following properties:
      | command | appd |
      | dir     | ..   |
      | timeout | 2m   |
    And the docker command with the following properties:
      | command                  | docker  |
      | dir                      | cloud   |
      | env.COMPOSE_PROJECT_NAME | library |
      | env.APPD_IMAGE           | appd:2  |
      | timeout                  | 3m      |
    And the appd command is run with "apply examples/library/compositions/library.yaml --as harbor-library"
    And the appd command's exit code is 0
    And the servers service with the following properties:
      | url | ${sys:host.url}/harbor-library/main/desk |
    And a GET request to /book/persuasion on servers
    And the library web app with the following properties:
      | url          | ${sys:host.url}/harbor-library/main/desk |
      | viewport     | 640x510                                  |
      | color scheme | light                                    |
    And the "/book/persuasion" page is opened
    And the page shows "96 pages left, about 20 a day"

    # demo: [voice 10s] [action] [show terminal] Two things usually keep people up at night: a server that dies, and an update of the platform itself. Let's do both, while somebody's using it.
    When the docker command is run with 'compose ps appd-east-a appd-east-b --format "{{.Service}}  {{.Image}}"'
    Then the docker command's exit code is 0

    # demo: [voice 2.5s] [show browser] Ada's extending a loan.
    When the "Keep longer" button is clicked
    Then the page shows "96 pages left, about 8 a day"

    # demo: [voice 3.6s] [show terminal] And we just pull the plug on one of the two servers.
    When the docker command is run with "compose kill appd-east-a"
    Then the docker command's exit code is 0

    # demo: [voice 6.8s] [show browser] [1s] She presses again, and nobody answers. So her browser holds on to it, instead of showing her an error.
    When the "Keep longer" button is clicked
    # demo: [1.5s]
    Then the page shows "96 pages left, about 6 a day"
    # demo: [2.2s]
    And the page shows "No connection"

    # demo: [voice 7.6s] [show browser] [2s] About twenty seconds later the other server has taken over, with everything that had been saved, and her click goes through.
    And within 90s the page does not show "No connection"
    And the request is executed on servers
    And the response body contains "about 6 a day" for response on servers

    # demo: [voice 8.4s] [show terminal] Now the update. Each server comes back with a new version of appd, one after the other. No maintenance window.
    When the docker command is run with "compose up -d --no-deps --wait appd-east-a"
    Then the docker command's exit code is 0
    When the docker command is run with "compose up -d --no-deps --wait appd-east-b"
    Then the docker command's exit code is 0
    When the docker command is run with 'compose ps appd-east-a appd-east-b --format "{{.Service}}  {{.Image}}"'
    Then the docker command's exit code is 0

    # demo: [voice 5.6s] [show browser] And Ada? She's still on the same page. She never even had to reload it.
    When the "Keep longer" button is clicked
    # demo: [0s]
    Then the page shows "96 pages left, about 4 a day"
    And the page does not show "No connection"
