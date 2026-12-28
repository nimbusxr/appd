# demo: [card 1.7s solid]
# demo: [card 3s solid] Others hear of it
@docs @events
Feature: Others hear of it in Kafka, as a video
  A component of the library says in one line that a book was lent. It is a message in Kafka a moment later. Then Kafka is away, books are lent all
  the same, and what happened meanwhile is there when Kafka is back.

  Scenario: Books are lent while Kafka is away, and the messages come later
    # demo: [cut]
    Given the library service with the following properties:
      | url | ${sys:host.url}/library/main |
    And the connect service with the following properties:
      | url | ${sys:connect.url} |
    And the small kafka service with the following properties:
      | brokers | ${sys:kafka.brokers} |
    And the library.loan kafka topic client
    And the library folder with the following properties:
      | path | demos/first-app/events |
    And the appd command with the following properties:
      | command | appd                   |
      | dir     | demos/first-app/events |
      | timeout | 3m                     |
    And the docker command with the following properties:
      | command | docker |
      | dir     | kafka  |
      | timeout | 3m     |
    And the appd command is run with "apply library.yaml"
    And the appd command's exit code is 0
    And the appd command is run with "apply level.yaml"
    And the appd command's exit code is 0
    And a PUT request to /connectors/library/config on connect
    And a request payload using an application/json payloads/connector.json resource for request on connect
    And the request payload property applications is 'library' for request on connect
    And the request is executed on connect
    And the response status code is 201 on connect
    And a POST request to /loans on library
    And a request payload using an application/json empty content template for request on library
    And the request payload properties for request on library are:
      | book | Walden |
      | to   | Ada    |
    And a 2nd ordered POST request to /loans on library
    And a request payload using an application/json empty content template for 2nd ordered request on library
    And the request payload properties for 2nd ordered request on library are:
      | book | Emma |
      | to   | Maya |
    And the level web app with the following properties:
      | url          | ${sys:host.url}/level/main/console |
      | viewport     | 1180x660                           |
      | color scheme | light                              |

    # demo: [voice 10.2s] [action] [show source] When something's saved here, another system has to know. The trouble is the moment in between: it's saved, and the message never went out.
    Then the loans/src/lib.rs file in the library folder contains "loan.begun"
    # demo: [voice 8.4s] This is the whole thing in appd. One line, and it's saved together with the loan. Either both are there, or neither.
    And the loans/src/lib.rs file in the library folder contains 'event("loan.begun"'

    # demo: [voice 2s] [show api] Ada borrows a book,
    When the request is executed on library
    # demo: [1s]
    Then the response status code is 201 on library

    # demo: [cut]
    Then the library.loan kafka event named first key is Walden
    When the "/cluster/ours/topic/library.loan" page is opened
    And within 60s the page shows "Walden"

    # demo: [voice 2.4s] [action] [show browser] and there it is in Kafka.
    Then the page shows "Walden"

    # demo: [voice 2.4s] [show terminal] So let's take Kafka away.
    When the docker command is run with "compose kill broker-1 broker-2"
    Then the docker command's exit code is 0

    # demo: [voice 5.7s] [show api] Maya borrows a book, and it just works. The library isn't even talking to Kafka.
    When the 2nd ordered request is executed on library
    Then the 2nd ordered response status code is 201 on library

    # demo: [voice 2s] [show terminal] Kafka comes back,
    When the docker command is run with "compose up -d --wait broker-1 broker-2"
    # demo: [1s]
    Then the docker command's exit code is 0

    # demo: [cut]
    And the library.loan kafka event named second key is Emma

    When the "/cluster/ours/topic/library.loan" page is opened
    Then within 60s the page shows "Emma"

    # demo: [voice 7s] [action] [show browser] and so does Maya's message. It was never lost. appd had it saved the whole time.
    And the page shows "Walden"
