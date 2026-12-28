Feature: What others look for at the root of an address
  Whoever wants to know something of a whole domain asks for it under /.well-known/: a phone, for one, asks
  there which app may open the domain's links. Such a file is an application's own. Its composition names
  it, and it is handed out as it is. All applications of a host share its root, so a name there is one
  application's, and no one's where appd says something there itself.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |

  Scenario: A file that a composition names is there for everybody, as it was written
    Given a PUT request to /_admin/apps/root-files/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.placard.artifact | placard@1.0.0                                                                                   |
      | wellKnown                               | {"root-files-links":"{ \"apps\":  [ \"library\" ] }","root-files.txt":"Write to the librarian"} |
    And a 2nd ordered GET request to /.well-known/root-files-links
    And a 3rd ordered GET request to /.well-known/root-files.txt
    When the request is executed
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response status code is 200
    And the response header content-type is "application/json" for 2nd ordered response
    And the response body contains '"apps":  [ "library" ]' for 2nd ordered response
    And the response header content-type is "text/plain; charset=utf-8" for 3rd ordered response
    And the response body contains 'Write to the librarian' for 3rd ordered response

  Scenario: A file with no ending that is not JSON is plain text, and a browser takes it for nothing else
    Given a PUT request to /_admin/apps/root-token/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.placard.artifact | placard@1.0.0                                              |
      | wellKnown                               | {"root-token-proof":"<script>7B2270737000</script> is it"} |
    And a 2nd ordered GET request to /.well-known/root-token-proof
    When the request is executed
    And the 2nd ordered request is executed
    Then the response status code is 200
    And the 2nd ordered response status code is 200
    And the response headers for 2nd ordered response match:
      | content-type            | ^text/plain; charset=utf-8$ |
      | x-content-type-options  | ^nosniff$                   |
      | content-security-policy | ^sandbox; .*$               |
    And the response body contains '<script>7B2270737000</script> is it' for 2nd ordered response

  Scenario: A name that one application has is refused to another, which is told whose it is
    Given a PUT request to /_admin/apps/root-first/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.placard.artifact | placard@1.0.0                         |
      | wellKnown                               | {"root-two-want":"[ \"the first\" ]"} |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/root-second/composition
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | scopes.main.components.placard.artifact | placard@1.0.0                          |
      | wellKnown                               | {"root-two-want":"[ \"the second\" ]"} |
    And a 3rd ordered GET request to /.well-known/root-two-want
    And a 4th ordered GET request to /_admin/apps/root-second
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 2nd ordered response status code is 409
    And the response payload property error.code is "OWNED" for 2nd ordered response
    And the response payload property error.message matches ^.*root-first.*$ for 2nd ordered response
    And the response payload property error.message matches ^.*/root-second/.well-known/root-two-want.*$ for 2nd ordered response
    And the response body contains 'the first' for 3rd ordered response
    And the response payload property generation is 0 for 4th ordered response

  Scenario: Two applications have a file of the same name, each at its own address
    Given a PUT request to /_admin/apps/root-one/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.placard.artifact | placard@1.0.0                            |
      | wellKnown                               | {"root-both-name":"[ \"one of them\" ]"} |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/root-other/composition
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | scopes.main.components.placard.artifact | placard@1.0.0                                                |
      | wellKnown                               | {"root-both-name":{"text":"[ \"the other\" ]","root":false}} |
    And a 3rd ordered GET request to /root-one/.well-known/root-both-name
    And a 4th ordered GET request to /root-other/.well-known/root-both-name
    And a 5th ordered GET request to /.well-known/root-both-name
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response body contains 'one of them' for 3rd ordered response
    And the response body contains 'the other' for 4th ordered response
    And the response body contains 'one of them' for 5th ordered response

  Scenario: Whoever hands a domain on to one application has there what an assistant looks for, of that application only
    Given a PUT request to /_admin/apps/root-domain/composition
    And a request payload using an application/json empty content template
    And the request payload property scopes.main.components.placard.artifact is "placard@1.0.0"
    And the request is executed
    And a 2nd ordered GET request to /root-domain/.well-known/oauth-authorization-server/root-domain
    And a 3rd ordered GET request to /root-domain/.well-known/oauth-authorization-server/root-elsewhere
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 200
    And the response payload property issuer is "${sys:host.url}/root-domain" for 2nd ordered response
    And the 3rd ordered response status code is 404

  Scenario: Once its application no longer names it, another may have the name
    Given a PUT request to /_admin/apps/root-leaves/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.placard.artifact | placard@1.0.0                       |
      | wellKnown                               | {"root-let-go":"[ \"the first\" ]"} |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/root-leaves/composition
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property scopes.main.components.placard.artifact is "placard@1.0.0" for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/root-comes/composition
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | scopes.main.components.placard.artifact | placard@1.0.0                        |
      | wellKnown                               | {"root-let-go":"[ \"the second\" ]"} |
    And a 4th ordered GET request to /.well-known/root-let-go
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 3rd ordered response status code is 200
    And the response body contains 'the second' for 4th ordered response

  Scenario: No application takes the name of what appd says there itself
    Given a PUT request to /_admin/apps/root-own/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.placard.artifact | placard@1.0.0                                                                  |
      | wellKnown                               | {"oauth-authorization-server":"{ \"issuer\": \"https://elsewhere.example\" }"} |
    And a 2nd ordered GET request to /_admin/apps/root-own
    When the request is executed
    And the 2nd ordered request is executed
    Then the response status code is 400
    And the response payload property error.code is "BAD_WELL_KNOWN"
    And the response payload property generation is 0 for 2nd ordered response

  Scenario: A file that is not what its name says is refused before anybody is given it
    Given a PUT request to /_admin/apps/root-wrong/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.placard.artifact | placard@1.0.0                                              |
      | wellKnown                               | {"root-wrong-links.json":"{ \"apps\": [ \"library\", ] }"} |
    And a 2nd ordered GET request to /.well-known/root-wrong-links.json
    When the request is executed
    And the 2nd ordered request is executed
    Then the response status code is 400
    And the response payload property error.message matches ^.*is.not.JSON.*$
    And the 2nd ordered response status code is 404

  Scenario: A node answers for its applications, and not for the domain
    Given a PUT request to /_admin/apps/root-node/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.placard.artifact | placard@1.0.0                         |
      | wellKnown                               | {"root-node-links":"[ \"library\" ]"} |
    And the request is executed
    And a GET request to /.well-known/root-node-links on edge
    When the request is executed on edge
    Then the response status code is 404 on edge
    And the response payload property error.code is "NO_NODE" for response on edge
