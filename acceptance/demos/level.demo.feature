# demo: [card 1.7s solid]
# demo: [card 3s solid] A console for Kafka
@docs @level
Feature: A console for Kafka, as a video
  Level shows what is in a Kafka cluster. While somebody looks at the messages of the payments, the Payments team adds a part of its own to that
  screen, which says each message in words. And a rule of the same team is in the way of whoever would delete their topic.

  Scenario: Another team adds a part to a screen that somebody is looking at
    # demo: [cut]
    Given the appd command with the following properties:
      | command | appd |
      | dir     | ..   |
      | timeout | 2m   |
    And the appd command is run with "apply examples/kafka/compositions/kafka.yaml"
    And the appd command's exit code is 0
    And the appd command is run with "remove kafka main payment-beside"
    And the appd command's exit code is 0
    And the level web app with the following properties:
      | url          | ${sys:host.url}/kafka/main/console |
      | viewport     | 1180x660                           |
      | color scheme | light                              |
    And the "/cluster/local/topic/payments.captured" page is opened
    And within 60s the page shows "payments.captured"
    And the page shows "currency"

    # demo: [voice 9s] [action] [show browser] Every company has that one internal tool everybody wants something added to. And one team that has to say: not this quarter.
    Then the page shows "payments.captured"

    # demo: [voice 10.3s] [show terminal] This is a console for Kafka, built with appd. The Payments team wants to read its messages in plain words. So they don't file a ticket. They just add it.
    When the appd command is run with "install kafka main kafka-payment-beside@1.2.0 --as payment-beside"
    Then the appd command's exit code is 0

    # demo: [voice 7.3s] [show browser] [pause 1s] And there's their column, on the page that was already open. The team that owns the console didn't change anything.
    Then the page shows "taken by"

    # demo: [voice 5.6s] [pause 1s] If you ever wonder who put what there, one key tells you, down to the version.
    When the t key is pressed
    Then the page shows "Payments"

    # demo: [voice 10.7s] [pause 1s] And it isn't only looks. Payments also brought a rule: nobody else deletes our topics. The console has to respect that, and it never heard of Payments.
    When the "/cluster/local/topic/payments.captured/delete" page is opened
    And the page shows "taken by"
    Then the page shows "Topics of payments are emptied and deleted by the payments team only"
