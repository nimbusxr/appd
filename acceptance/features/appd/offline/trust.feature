Feature: An application runs only what the teams its operator trusts have signed
  A team signs the artifacts it builds. An operator signs one document for an application:
  the teams it trusts, and the origin that serves it. From then on the origin installs
  nothing else, and a node that knows its operator's key checks all of it again for itself:
  the origin's word, the operator's document, and each team's signature on what it is sent.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |

  Scenario: Nothing unsigned is installed where the operator has said whom to trust
    Given the appd command is run with 'trust trust-unsigned --key acceptance/keys/operator.json --team fashion=acceptance/keys/fashion.json'
    And a PUT request to /_admin/apps/trust-unsigned/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.ecommerce.components.inventory | inventory@1.0.0 |
    And a 2nd ordered GET request to /trust-unsigned/ecommerce/inventory/online/tee
    When the request is executed
    And the 2nd ordered request is executed
    Then the response status code is 400
    And the response payload properties are:
      | error.code    | UNTRUSTED                                                                                           |
      | error.message | artifact inventory@1.0.0 is not signed; "trust-unsigned" runs only what a team it trusts has signed |
    And the 2nd ordered response status code is 404

  Scenario: What a trusted team signed is installed
    Given the appd command is run with 'publish examples/omnichannel/components/catalog --built --key acceptance/keys/fashion.json'
    And the appd command is run with 'trust trust-signed --key acceptance/keys/operator.json --team fashion=acceptance/keys/fashion.json'
    And a PUT request to /_admin/apps/trust-signed/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.ecommerce.components.catalog | catalog@1.0.0 |
    And a 2nd ordered GET request to /trust-signed/ecommerce/products/tee
    And a 3rd ordered GET request to /_admin/apps/trust-signed/trust
    When the request is executed
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response status code is 200
    And the 2nd ordered response status code is 200
    And the response payload property name is "Everyday Crew Tee" for 2nd ordered response
    And the response payload properties for 3rd ordered response are:
      | app           | trust-signed                                 |
      | teams.fashion | HdzvDiBknc3qmzv/Kcy9sM09Sb0TGt3mQaggEZtpuv4= |
      | signer        | rg4V2rTR14RtXYYYnE4xZWiPMkcDJR6zNjiBTuHmIN0= |

  Scenario: What someone else signed is not installed
    Given the appd command is run with 'publish acceptance/test-components/slow --built --key acceptance/keys/stranger.json'
    And the appd command is run with 'trust trust-stranger --key acceptance/keys/operator.json --team fashion=acceptance/keys/fashion.json'
    And a PUT request to /_admin/apps/trust-stranger/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.ecommerce.components.slow | slow@1.0.0 |
    When the request is executed
    Then the response status code is 400
    And the response payload properties are:
      | error.code    | UNTRUSTED                                                                                                                           |
      | error.message | artifact slow@1.0.0 is signed by a key this application does not trust; "trust-stranger" runs only what a team it trusts has signed |

  Scenario: Only the operator who first spoke for an application says whom it trusts
    Given the appd command is run with 'trust trust-rival --key acceptance/keys/operator.json --team fashion=acceptance/keys/fashion.json'
    And a GET request to /_admin/apps/trust-rival/trust
    When the appd command is run with 'trust trust-rival --key acceptance/keys/rival.json --team rival=acceptance/keys/rival.json'
    And the request is executed
    Then the appd command's exit code is 1
    And the appd command's error output contains 'already has an operator, and this document is signed by someone else'
    And the response payload properties are:
      | signer        | rg4V2rTR14RtXYYYnE4xZWiPMkcDJR6zNjiBTuHmIN0= |
      | teams.fashion | HdzvDiBknc3qmzv/Kcy9sM09Sb0TGt3mQaggEZtpuv4= |
      | teams.rival   | undefined                                    |

  Scenario: A signature that is not the key's own is not accepted with an artifact
    Given a PUT request to /_admin/artifacts/catalog/1.0.0
    And a request payload using an application/json compositions/forged.json resource
    When the request is executed
    Then the response status code is 400
    And the response payload property error.code is "BAD_SIGNATURE"

  Scenario: A node that knows its operator checks for itself what it is sent
    Given the appd command is run with 'publish examples/omnichannel/components/catalog --built --key acceptance/keys/fashion.json'
    And the appd command is run with 'trust trust-node --key acceptance/keys/operator.json --team fashion=acceptance/keys/fashion.json'
    And a PUT request to /_admin/apps/trust-node/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.ecommerce.components.catalog.artifact | catalog@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/trust-node on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin   | ${sys:host.url}                              |
      | app      | trust-node                                   |
      | operator | rg4V2rTR14RtXYYYnE4xZWiPMkcDJR6zNjiBTuHmIN0= |
    When the request is executed on edge
    Then the response status code is 200 on edge
    And the response payload properties for response on edge are:
      | verified      | true                            |
      | problem       | null                            |
      | components[0] | ecommerce/catalog catalog@1.0.0 |

  Scenario: A node that knows its operator runs nothing its operator has not vouched for
    Given a PUT request to /_admin/apps/trust-none/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.ecommerce.components.pricing.artifact | pricing@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/trust-none on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin   | ${sys:host.url}                              |
      | app      | trust-none                                   |
      | operator | rg4V2rTR14RtXYYYnE4xZWiPMkcDJR6zNjiBTuHmIN0= |
    When the request is executed on edge
    Then the response payload properties for response on edge are:
      | verified      | false                                                                                        |
      | generation    | null                                                                                         |
      | components[0] | undefined                                                                                    |
      | problem       | this node runs only what its operator vouches for, and the application has no trust document |

  Scenario: A node that knows another operator does not take this one's word
    Given the appd command is run with 'publish examples/omnichannel/components/catalog --built --key acceptance/keys/fashion.json'
    And the appd command is run with 'trust trust-other --key acceptance/keys/operator.json --team fashion=acceptance/keys/fashion.json'
    And a PUT request to /_admin/apps/trust-other/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.ecommerce.components.catalog.artifact | catalog@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/trust-other on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin   | ${sys:host.url}                              |
      | app      | trust-other                                  |
      | operator | w5umWPPhrThoyO9lnlpckHyQU2a6egg8CKJUUWxqJDE= |
    When the request is executed on edge
    Then the response payload properties for response on edge are:
      | verified      | false                                                    |
      | components[0] | undefined                                                |
      | problem       | the trust document is not signed by this node's operator |
