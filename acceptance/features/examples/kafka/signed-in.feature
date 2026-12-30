@kafka
Feature: The console signs in to a Kafka that wants to be told a password
  The composition says who signs in, with what, and how this Kafka is told. No component has the password.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: Somebody looks at the brokers of a Kafka that wants a password
    Given a PUT request to /_admin/apps/level-told/composition
    And a request payload using an application/json compositions/level.json resource
    And the request is executed
    And a 2nd ordered GET request to /level-told/main/clusters/strict/brokers
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | brokers[0].id | 1 |
      | brokers[1].id | 2 |

  Scenario: Whoever set the console up with a wrong password reads whose it is
    Given a PUT request to /_admin/apps/level-mistaken/composition
    And a request payload using an application/json compositions/level.json resource
    And the request payload properties are:
      | scopes.main.components.cluster.config.outside.strict.password.$secret | made-up/another-one |
    And the request is executed
    And a 2nd ordered GET request to /level-mistaken/main/clusters/strict/brokers
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 502
    And the response payload properties for 2nd ordered response are:
      | error.message | The password for "console" was refused by localhost:19294 |

  Scenario: Whoever has not said how this Kafka is told a password reads where that is to be found
    Given a PUT request to /_admin/apps/level-untold/composition
    And a request payload using an application/json compositions/level.json resource
    And the request payload properties are:
      | scopes.main.components.cluster.config.outside.strict.says | undefined |
    And the request is executed
    And a 2nd ordered GET request to /level-untold/main/clusters/strict/brokers
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 503
    And the response payload properties for 2nd ordered response are:
      | error.message | "strict" wants the password itself, and nothing says how it is told one: the composition does, in "says", beside "password". For Kafka it has two entries, which are in this console's README, to be copied |
