Feature: What a component says happened is something others can go by
  A component does not wait when it says that something happened. So it hears later that appd could not tell anybody of
  it, and has perhaps gone on as if it could. It is ended then, and whoever asked is not told that all went well.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: What does not say what it is about ends the component that said it
    Given a POST request to /_admin/apps/events-about/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | two-steps@1.0.0 |
      | name     | steps           |
    And the request is executed
    And a 2nd ordered POST request to /events-about/main/steps
    And the request header idempotency-key is 'events-about-1' for 2nd ordered request
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | ms    | 0  |
      | about | "" |
    And a 3rd ordered GET request to /events-about/main/steps
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 502
    And the response payload properties for 2nd ordered response are:
      | error.message | the event steps.taken has to say what it is about, in 1 to 200 characters |
    # It went no further than the step it had taken before.
    And the response payload properties for 3rd ordered response are:
      | first  | 1 |
      | second | 0 |
