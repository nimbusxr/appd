Feature: A component asks a system that goes by the method and the status
  Most systems speak of things by their address: GET asks for one, PUT and DELETE change it, and the status says what
  came of it. A component says which it wants, and hears what the system answered, a 404 too. Somebody who only looks is
  shown what such a system has, and changes nothing there. What is changed is asked again under the same name until the
  system has answered, as everything is that is done outside.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    # A library's catalogue, which somebody else runs (models/mappings/catalogue.json).
    And the mocked catalogue service with the following properties:
      | url | ${sys:models.url} |

  Scenario: Somebody who only looks is shown what a system has
    Given a POST request to /_admin/apps/http-there/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                     | lookout@1.0.0                          |
      | config.outside.catalogue.url | http://models.localhost:8086/catalogue |
    And the request is executed
    And a 2nd ordered GET request to /http-there/main/http?system=catalogue&path=/books/there
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | heard.status     | 200         |
      | heard.body.title | Middlemarch |

  Scenario: What a system does not have is an answer
    Given a POST request to /_admin/apps/http-nowhere/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                     | lookout@1.0.0                          |
      | config.outside.catalogue.url | http://models.localhost:8086/catalogue |
    And the request is executed
    And a 2nd ordered GET request to /http-nowhere/main/http?system=catalogue&path=/books/nowhere
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | heard.status          | 404                   |
      | heard.body.error_code | 40401                 |
      | heard.body.message    | There is no such book |

  Scenario: A system is asked each time somebody looks
    Given a POST request to /_admin/apps/http-again/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                     | lookout@1.0.0                          |
      | config.outside.catalogue.url | http://models.localhost:8086/catalogue |
    And the request is executed
    And a 2nd ordered GET request to /http-again/main/http?system=catalogue&path=/books/again
    And a 3rd ordered GET request to /http-again/main/http?system=catalogue&path=/books/again
    And the 2nd ordered request is executed
    When the 3rd ordered request is executed
    Then the response payload property heard.body.copies is 3 for 2nd ordered response
    And the response payload property heard.body.copies is 2 for 3rd ordered response

  Scenario: A system that has no time says so to whoever looks, and is not asked again
    Given a POST request to /_admin/apps/http-busy/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                     | lookout@1.0.0                          |
      | config.outside.catalogue.url | http://models.localhost:8086/catalogue |
    And the request is executed
    And a 2nd ordered GET request to /http-busy/main/http?system=catalogue&path=/books/busy
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | heard.status       | 503                                 |
      | heard.body.message | The catalogue is being put in order |
    And the mocked GET request to path /catalogue/books/busy named busy was received by catalogue
    And the mocked request named busy on catalogue was received exactly 1 time

  Scenario: Whoever looks is told when nobody answers
    Given a POST request to /_admin/apps/http-away/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                     | lookout@1.0.0      |
      | config.outside.catalogue.url | http://127.0.0.1:9 |
    And the request is executed
    And a 2nd ordered GET request to /http-away/main/http?system=catalogue&path=/books/there
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 504
    And the response payload property error.message is '"catalogue" does not answer' for 2nd ordered response

  Scenario: Somebody who only looks changes nothing there
    Given a POST request to /_admin/apps/http-looks/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                     | lookout@1.0.0                          |
      | config.outside.catalogue.url | http://models.localhost:8086/catalogue |
    And the request is executed
    And a 2nd ordered GET request to /http-looks/main/http?method=DELETE&system=catalogue&path=/books/gone
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 405
    And the response payload property error.message is 'only a change asks something of the outside that may change something there, and this request only looks' for 2nd ordered response

  Scenario: Somebody who only looks has something checked that a system wants a body for
    Given a POST request to /_admin/apps/http-checks/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                     | lookout@1.0.0                          |
      | config.outside.catalogue.url | http://models.localhost:8086/catalogue |
    And the request is executed
    And a 2nd ordered GET request to /http-checks/main/http?looks=true&method=POST&system=catalogue&path=/books/check&body=%7B%22title%22:%22Emma%22%7D
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload properties for 2nd ordered response are:
      | heard.status        | 200    |
      | heard.body.complete | false  |
      | heard.body.missing  | author |
    And the mocked POST request to path /catalogue/books/check named checked was received by catalogue
    And the mocked request named checked on catalogue was received exactly 1 time

  Scenario: Nobody is believed that deleting changes nothing
    Given a POST request to /_admin/apps/http-deletes/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                     | lookout@1.0.0                          |
      | config.outside.catalogue.url | http://models.localhost:8086/catalogue |
    And the request is executed
    And a 2nd ordered GET request to /http-deletes/main/http?looks=true&method=DELETE&system=catalogue&path=/books/gone
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 502
    And the response payload property error.message matches ^a.DELETE.changes.something:.*$ for 2nd ordered response

  Scenario: What a system refuses is an answer, and it is asked once
    Given a POST request to /_admin/apps/http-taken/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                     | lookout@1.0.0                          |
      | config.outside.catalogue.url | http://models.localhost:8086/catalogue |
    And the request is executed
    And a 2nd ordered POST request to /http-taken/main/http
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | method     | PUT          |
      | system     | catalogue    |
      | path       | /books/taken |
      | body.title | Emma         |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response payload properties for 2nd ordered response are:
      | heard.status       | 409                                    |
      | heard.body.message | There is another book with this number |
    And the mocked PUT request to path /catalogue/books/taken named taken was received by catalogue
    And the mocked request named taken on catalogue was received exactly 1 time

  Scenario: A change that a system has not answered is asked again until it has
    Given a POST request to /_admin/apps/http-later/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                     | lookout@1.0.0                          |
      | config.outside.catalogue.url | http://models.localhost:8086/catalogue |
    And the request is executed
    And a 2nd ordered POST request to /http-later/main/http
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | method     | PUT                  |
      | system     | catalogue            |
      | path       | /books/answers-later |
      | body.title | Emma                 |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response payload properties for 2nd ordered response are:
      | heard.status     | 200  |
      | heard.body.title | Emma |
    And the mocked PUT request to path /catalogue/books/answers-later named answers-later was received by catalogue
    And the mocked request named answers-later on catalogue was received exactly 2 times

  Scenario: Something is deleted where the answer has no words
    Given a POST request to /_admin/apps/http-gone/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                     | lookout@1.0.0                          |
      | config.outside.catalogue.url | http://models.localhost:8086/catalogue |
    And the request is executed
    And a 2nd ordered POST request to /http-gone/main/http
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | method | DELETE      |
      | system | catalogue   |
      | path   | /books/gone |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response payload properties for 2nd ordered response are:
      | heard.status | 204  |
      | heard.body   | null |
    And the mocked DELETE request to path /catalogue/books/gone named gone was received by catalogue
    And the mocked request named gone on catalogue was received exactly 1 time
