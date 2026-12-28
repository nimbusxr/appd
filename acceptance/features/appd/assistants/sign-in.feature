Feature: The person lets an assistant in
  An assistant outside the application (Claude, or any that speaks MCP) is let in by the person,
  with OAuth 2.1 as MCP has it: appd is each application's sign-in. The assistant says what it is
  at an address of its own (here the model mock stands in for it), sends the person to appd with
  a PKCE challenge, and the person, signed in to the shop in their browser, sees which assistant
  asks and what it will be able to do. Allowed, the assistant is sent back with a code and appd's
  name; nothing else is believed.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the mocked assistant service with the following properties:
      | url | ${sys:models.url} |

  Scenario: The person is asked, and told what the assistant will be able to do
    Given a PUT request to /_admin/apps/signin-asked/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the signin web app with the following properties:
      | url                                                    | ${sys:host.url}/signin-asked |
      | local storage.appd:signin-asked/ecommerce/shop:session | key-ada-5d0c81f3             |
    When the "/_oauth/authorize?response_type=code&client_id=http%3A%2F%2Fassistant.localhost%3A8086%2Fassistant%2Fclient.json&redirect_uri=http%3A%2F%2Fassistant.localhost%3A8086%2Fassistant%2Fback&code_challenge=zyVHSrORvoRVP2LnZFvUsjduW_DeWB-SuL7rSiT1Bj4&code_challenge_method=S256&state=signin-asked&scope=read%20act&resource=http%3A%2F%2F127.0.0.1%3A8787%2Fsignin-asked%2Fecommerce%2F_mcp%2Fshop" page is opened
    Then the page shows "Let Test Assistant use Hartwell for you?"
    And the page shows "It will send you back to assistant.localhost:8086"
    And the page shows "Call for assistance"
    And the page shows "This ends after 365 days, or once it has not come for 30 days."

  Scenario: The person allows it, and the assistant is sent back with a code and appd's name
    Given a PUT request to /_admin/apps/signin-allowed/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the signin web app with the following properties:
      | url                                                      | ${sys:host.url}/signin-allowed |
      | local storage.appd:signin-allowed/ecommerce/shop:session | key-ada-5d0c81f3               |
    And the "/_oauth/authorize?response_type=code&client_id=http%3A%2F%2Fassistant.localhost%3A8086%2Fassistant%2Fclient.json&redirect_uri=http%3A%2F%2Fassistant.localhost%3A8086%2Fassistant%2Fback&code_challenge=zyVHSrORvoRVP2LnZFvUsjduW_DeWB-SuL7rSiT1Bj4&code_challenge_method=S256&state=signin-allowed&scope=read&resource=http%3A%2F%2F127.0.0.1%3A8787%2Fsignin-allowed%2Fecommerce%2F_mcp%2Fshop" page is opened
    When the "Allow" button is clicked
    Then the page shows "Connected to Hartwell."
    And none of the mocked GET requests to path /assistant/back on assistant have the query parameters:
      | parameter | value         |
      | error     | access_denied |
    And the mocked GET request to path /assistant/back named sent-back-allowed was received by assistant
    And the query parameters for mocked request named sent-back-allowed on assistant are:
      | parameter | value                          |
      | state     | signin-allowed                 |
      | iss       | ${sys:host.url}/signin-allowed |

  Scenario: Where a load balancer has the certificate, the person allows it over HTTPS
    Given a PUT request to /_admin/apps/signin-https/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And the signin web app with the following properties:
      | url                                                    | ${sys:https.url}/signin-https |
      | tls.verify                                             | false                         |
      | local storage.appd:signin-https/ecommerce/shop:session | key-ada-5d0c81f3              |
    And the "/_oauth/authorize?response_type=code&client_id=http%3A%2F%2Fassistant.localhost%3A8086%2Fassistant%2Fclient.json&redirect_uri=http%3A%2F%2Fassistant.localhost%3A8086%2Fassistant%2Fback&code_challenge=zyVHSrORvoRVP2LnZFvUsjduW_DeWB-SuL7rSiT1Bj4&code_challenge_method=S256&state=signin-https&scope=read&resource=https%3A%2F%2Flocalhost%3A8443%2Fsignin-https%2Fecommerce%2F_mcp%2Fshop" page is opened
    When the "Allow" button is clicked
    Then the page shows "Connected to Hartwell."
    And the mocked GET request to path /assistant/back named sent-back-https was received by assistant
    And the query parameters for mocked request named sent-back-https on assistant are:
      | parameter | value                         |
      | state     | signin-https                  |
      | iss       | ${sys:https.url}/signin-https |

  Scenario Outline: Of two load balancers that each say how they were asked, the outer one counts
    Given a PUT request to /_admin/apps/<app>/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered GET request to /.well-known/oauth-protected-resource/<app>/ecommerce/_mcp/shop
    And the request header x-forwarded-proto is "<said>" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload property resource is "<resource>" for 2nd ordered response

    Examples:
      | app          | said        | resource                                                |
      | signin-outer | https, http | https://127.0.0.1:8787/signin-outer/ecommerce/_mcp/shop |
      | signin-inner | http,https  | http://127.0.0.1:8787/signin-inner/ecommerce/_mcp/shop  |

  Scenario Outline: What says neither http nor https of how it was sent is refused, also where it names an address
    Given a GET request to /signin-no-word/ecommerce/shop
    And the request header x-forwarded-proto is "<said>"
    When the request is executed
    Then the response status code is 400
    And the response payload property error.code is "BAD_REQUEST"

    Examples:
      | said                          |
      | nothing                       |
      | http://127.0.0.1:8787/_ready? |

  @asvs:10.4.1
  Scenario: An assistant that asks to be sent back somewhere it did not name is not let in
    Given a PUT request to /_admin/apps/signin-elsewhere/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered GET request to /signin-elsewhere/_oauth/authorize?response_type=code&client_id=http%3A%2F%2Fassistant.localhost%3A8086%2Fassistant%2Fclient.json&redirect_uri=http%3A%2F%2Fattacker.localhost%2Fstolen&code_challenge=zyVHSrORvoRVP2LnZFvUsjduW_DeWB-SuL7rSiT1Bj4&code_challenge_method=S256&state=signin-elsewhere&resource=http%3A%2F%2F127.0.0.1%3A8787%2Fsignin-elsewhere%2Fecommerce%2F_mcp%2Fshop
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 400
    And the response body contains "the address to send you back to is not one this assistant named" for 2nd ordered response

  @asvs:10.4.6
  Scenario Outline: An assistant that does not use PKCE, or not with S256, is sent back with an error
    Given a PUT request to /_admin/apps/<app>/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered GET request to /<app>/_oauth/authorize?response_type=code&client_id=http%3A%2F%2Fassistant.localhost%3A8086%2Fassistant%2Fclient.json&redirect_uri=http%3A%2F%2Fassistant.localhost%3A8086%2Fassistant%2Fback&state=<app>&resource=http%3A%2F%2F127.0.0.1%3A8787%2F<app>%2Fecommerce%2F_mcp%2Fshop<challenge>
    When the 2nd ordered request is executed
    Then the mocked GET request to path /assistant/back named <sent back> was received by assistant
    And the query parameters for mocked request named <sent back> on assistant are:
      | parameter         | value                      |
      | error             | invalid_request            |
      | error_description | PKCE with S256 is required |
      | iss               | ${sys:host.url}/<app>      |
      | state             | <app>                      |

    Examples:
      | app          | challenge                                                                               | sent back              |
      | signin-pkce  |                                                                                         | sent-back-without-pkce |
      | signin-plain | &code_challenge=zyVHSrORvoRVP2LnZFvUsjduW_DeWB-SuL7rSiT1Bj4&code_challenge_method=plain | sent-back-with-plain   |

  @asvs:10.4.6
  Scenario: A code is worth nothing to whoever did not ask for it
    Given a PUT request to /_admin/apps/signin-code-copied/composition
    And a request payload using an application/json robins-desk.json resource
    And the request is executed
    And the assistant command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    When the assistant command is run with 'send acceptance/features/appd/assistants/code-copied.json'
    Then the assistant command's output has the following properties:
      | allowed.status                | 200                                          |
      | copied.status                 | 400                                          |
      | copied.body.error             | invalid_grant                                |
      | copied.body.error_description | the code verifier does not fit the challenge |

  Scenario: A code that was never given is not exchanged
    Given a PUT request to /_admin/apps/signin-code/composition
    And a request payload using an application/json compositions/retail.json resource
    And the request is executed
    And a 2nd ordered POST request to /signin-code/_oauth/token
    And a request payload using an application/x-www-form-urlencoded empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | grant_type    | authorization_code                                |
      | code          | a-code-nobody-was-given                           |
      | client_id     | ${sys:assistant.client}                           |
      | redirect_uri  | http://assistant.localhost:8086/assistant/back    |
      | code_verifier | the-test-assistants-own-verifier-0123456789abcdef |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 400
    And the response payload properties for 2nd ordered response are:
      | error             | invalid_grant                         |
      | error_description | this code is unknown, used or expired |

  @asvs:10.4.2
  Scenario: A code that comes a second time was copied, and what it was exchanged for is good for nothing
    Given a PUT request to /_admin/apps/signin-code-twice/composition
    And a request payload using an application/json robins-desk.json resource
    And the request is executed
    And the assistant command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    When the assistant command is run with 'send acceptance/features/appd/assistants/code-twice.json'
    Then the assistant command's output has the following properties:
      | let-in.status                 | 200                        |
      | looks.status                  | 200                        |
      | same-code-again.status        | 400                        |
      | same-code-again.body.error    | invalid_grant              |
      | looks-again.status            | 401                        |
      | renews.status                 | 400                        |
      | renews.body.error_description | this assistant was cut off |

  @asvs:10.4.5
  Scenario: So it is with a pass that an assistant has already changed for the next
    Given a PUT request to /_admin/apps/signin-pass-twice/composition
    And a request payload using an application/json robins-desk.json resource
    And the request is executed
    And the assistant command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    When the assistant command is run with 'send acceptance/features/appd/assistants/pass-twice.json'
    Then the assistant command's output has the following properties:
      | renews.status                       | 200                        |
      | looks.status                        | 200                        |
      | same-pass-again.status              | 400                        |
      | same-pass-again.body.error          | invalid_grant              |
      | looks-again.status                  | 401                        |
      | renews-again.status                 | 400                        |
      | renews-again.body.error_description | this assistant was cut off |

  @asvs:10.4.9
  Scenario: Whoever let an assistant in sees that it is, and nobody else does
    Given a PUT request to /_admin/apps/signin-seen/composition
    And a request payload using an application/json robins-desk.json resource
    And the request is executed
    And the assistant command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    When the assistant command is run with 'send acceptance/features/appd/assistants/seen.json'
    Then the assistant command's output has the following properties:
      | before-it-came.body.assistants        | []                      |
      | robin-sees.body.assistants[0].name    | Test Assistant          |
      | robin-sees.body.assistants[0].address | ${sys:assistant.client} |
      | robin-sees.body.assistants[0].shell   | desk                    |
      | robin-sees.body.assistants[0].acts    | false                   |
      | kim-sees.body.assistants              | []                      |

  @asvs:10.4.9
  Scenario: They cut it off, which nobody else can, and it is told nothing from then on
    Given a PUT request to /_admin/apps/signin-cut-off/composition
    And a request payload using an application/json robins-desk.json resource
    And the request is executed
    And the assistant command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    When the assistant command is run with 'send acceptance/features/appd/assistants/cut-off.json'
    Then the assistant command's output has the following properties:
      | kim-cuts.body.cut                | false                      |
      | looks.status                     | 200                        |
      | robin-cuts.body.cut              | true                       |
      | looks-again.status               | 401                        |
      | renews.status                    | 400                        |
      | renews.body.error_description    | this assistant was cut off |
      | robin-sees-again.body.assistants | []                         |

  @asvs:10.4.8
  Scenario: However much it is used, some day an assistant has to ask again
    Given a PUT request to /_admin/apps/signin-some-day/composition
    And a request payload using an application/json robins-desk.json resource
    And the request payload properties are:
      | scopes.main.components.desk.config.assistants.ends | 10s |
    And the request is executed
    And the assistant command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    When the assistant command is run with 'send acceptance/features/appd/assistants/some-day.json'
    Then the assistant command's output has the following properties:
      | renews.status                       | 200                                            |
      | looks.status                        | 200                                            |
      | looks-until-it-is-over.status       | 401                                            |
      | renews-again.status                 | 400                                            |
      | renews-again.body.error_description | this refresh token is unknown, used or expired |

  Scenario: Whom somebody let in is told to the component that the composition hands it, and to no other
    Given a PUT request to /_admin/apps/signin-not-handed/composition
    And a request payload using an application/json robins-desk.json resource
    And the request payload properties are:
      | scopes.main.components.placard.config.assistants | false |
    And the request is executed
    And a 2nd ordered GET request to /signin-not-handed/main/assistants
    And the request header authorization is "Bearer key-robin" for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 403
    And the response payload property error.message is 'main/placard is not handed the assistants that people let in: its composition says which is, with "assistants": true' for 2nd ordered response

  Scenario: A device with no connection says that it does not know whom somebody let in
    Given the edge service with the following properties:
      | url | ${sys:edge.url} |
    And a PUT request to /_admin/apps/signin-away/composition
    And a request payload using an application/json robins-desk.json resource
    And the request payload properties are:
      | scopes.main.components.placard.artifact | roaming-placard@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/signin-away on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | signin-away     |
    And the request is executed on edge
    And a 2nd ordered GET request to /@signin-away/signin-away/main/assistants on edge
    And the request header authorization is "Bearer key-robin" for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/signin-away/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered GET request to /@signin-away/signin-away/main/assistants on edge
    And the request header authorization is "Bearer key-robin" for 4th ordered request on edge
    When the 4th ordered request is executed on edge
    Then the 2nd ordered response status code is 200 on edge
    And the 4th ordered response status code is 503 on edge
    And the response payload property error.message is "only the origin knows which assistants somebody let in" for 4th ordered response on edge

  @cloud
  Scenario: Anybody can ask, and nothing is written down of it until somebody allows it, once
    Given the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |
    And the assistant command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the allowed-search command with the following properties:
      | command | mise exec -- node acceptance/cloud/holds.mjs |
      | dir     | ..                                           |
      | timeout | 8m                                           |
    And the asked-search command with the following properties:
      | command | mise exec -- node acceptance/cloud/holds.mjs |
      | dir     | ..                                           |
      | timeout | 8m                                           |
    And the own-cloud command is run with "signin-nobody"
    And a PUT request to /_admin/apps/signin-nobody/composition
    And a request payload using an application/json robins-desk.json resource
    And the request is executed
    When the assistant command is run with 'send acceptance/features/appd/assistants/only-asked.json'
    And the allowed-search command is run with 'signin-nobody word-let-in-41c7d2 --until everywhere'
    And the asked-search command is run with 'signin-nobody word-only-asked-b83e09'
    Then the assistant command's output has the following properties:
      | only-asks.status                 | 200                       |
      | allowed.status                   | 200                       |
      | allowed-again.status             | 400                       |
      | allowed-again.body.error.message | this was answered already |
    And the allowed-search command's output contains "bucket east"
    And the allowed-search command's output contains "disk follower"
    And the asked-search command's output has the following properties:
      | word-only-asked-b83e09 | [] |
