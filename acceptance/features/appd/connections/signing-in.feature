Feature: A component signs in without being told the password
  A broker or a database often wants to know who is there. The composition says who: a user and a password, or the name
  of a secret. The component speaks that system's language and leads the conversation, but the step that takes the
  password is its host's. It is told a proof, which is good for this one conversation, or nothing at all.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  # (The payment provider is any system here: the component makes up what one would answer.)
  Scenario: It is told whom to sign in as, and a proof
    Given a POST request to /_admin/apps/sign-in-proof/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                 | lookout@1.0.0              |
      | config.outside.provider.tcp              | provider.localhost:8789    |
      | config.outside.provider.user             | reader                     |
      | config.outside.provider.password.$secret | made-up/a-made-up-password |
    And the request is executed
    And a 2nd ordered POST request to /sign-in-proof/main/sign-in
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | provider      |
      | by     | SCRAM-SHA-256 |
      | salt   | c2FsdA==      |
      | rounds | 4096          |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response payload properties for 2nd ordered response are:
      | config | {"outside": ["provider"]} |
      | user   | reader                    |
      | at     | provider.localhost:8789   |
    And the response payload property told[0] matches ^n,,n=reader,r=[0-9a-f-]{36}$ for 2nd ordered response
    And the response payload property told[1] matches ^c=biws,r=[0-9a-f-]{36}more,p=[A-Za-z0-9+/]{43}=$ for 2nd ordered response

  Scenario: A system that does not prove that it knows the password too is not believed
    Given a POST request to /_admin/apps/sign-in-false/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                 | lookout@1.0.0               |
      | config.outside.provider.tcp              | provider.localhost:8789     |
      | config.outside.provider.user             | reader                      |
      | config.outside.provider.password.$secret | made-up/another-made-up-one |
    And the request is executed
    And a 2nd ordered POST request to /sign-in-false/main/sign-in
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | provider      |
      | by     | SCRAM-SHA-512 |
      | salt   | c2FsdA==      |
      | rounds | 4096          |
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | ended | provider.localhost:8789 does not know the password itself: it is not who it should be |

  Scenario: Nothing is proved to a system that would make the password easy to guess
    Given a POST request to /_admin/apps/sign-in-easy/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                 | lookout@1.0.0               |
      | config.outside.provider.tcp              | provider.localhost:8789     |
      | config.outside.provider.user             | reader                      |
      | config.outside.provider.password.$secret | made-up/a-third-made-up-one |
    And the request is executed
    And a 2nd ordered POST request to /sign-in-easy/main/sign-in
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | provider      |
      | by     | SCRAM-SHA-256 |
      | salt   | c2FsdA==      |
      | rounds | 1             |
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | ended | "provider" does not sign anybody in as it should: it asks for 1 rounds, and 4096 to 100000 are taken |

  Scenario: The password itself is told to nobody over a connection that is not encrypted
    Given a POST request to /_admin/apps/sign-in-plain/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                 | lookout@1.0.0                |
      | config.outside.provider.tcp              | provider.localhost:8789      |
      | config.outside.provider.user             | reader                       |
      | config.outside.provider.password.$secret | made-up/a-fourth-made-up-one |
    And the request is executed
    And a 2nd ordered POST request to /sign-in-plain/main/sign-in
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | provider |
      | by     | PLAIN    |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 503
    And the response payload properties for 2nd ordered response are:
      | error.message | "provider" wants the password itself, and the connection is not encrypted, so it is not told: say "tls" in the composition |

  Scenario: Whoever writes a composition hears at once that a password would be told over a connection that is not encrypted
    Given a POST request to /_admin/apps/sign-in-open/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                 | lookout@1.0.0               |
      | config.outside.provider.tcp              | provider.localhost:8789     |
      | config.outside.provider.user             | reader                      |
      | config.outside.provider.password.$secret | made-up/a-sixth-made-up-one |
      | config.outside.provider.says             | ["{password}"]              |
    When the request is executed
    Then the response payload properties are:
      | error.code    | BAD_OUTSIDE                                                                                                                   |
      | error.message | what the composition has in "says" for "provider" tells it a password, and the connection is not encrypted: say "tls" as well |

  Scenario: Whoever writes a composition hears at once of a word in it that stands for nothing
    Given a POST request to /_admin/apps/sign-in-misspelt/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                 | lookout@1.0.0                 |
      | config.outside.provider.tcp              | provider.localhost:8789       |
      | config.outside.provider.tls              | true                          |
      | config.outside.provider.user             | reader                        |
      | config.outside.provider.password.$secret | made-up/a-seventh-made-up-one |
      | config.outside.provider.says             | ["{user} {pasword}"]          |
    When the request is executed
    Then the response payload properties are:
      | error.code    | BAD_OUTSIDE                                                                                                  |
      | error.message | what the composition has in "says" for "provider" cannot be sent: {pasword} is neither {user} nor {password} |

  # (What a component says first could be the beginning of something that the system keeps for it, with the password in the middle.)
  Scenario: The password is not told where a component has said something before
    Given a POST request to /_admin/apps/sign-in-late/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                 | lookout@1.0.0               |
      | config.outside.provider.tcp              | provider.localhost:8789     |
      | config.outside.provider.user             | reader                      |
      | config.outside.provider.password.$secret | made-up/a-fifth-made-up-one |
    And the request is executed
    And a 2nd ordered POST request to /sign-in-late/main/sign-in
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | provider         |
      | by     | PLAIN            |
      | first  | A note for Emma: |
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | error.message | "provider" is told the password before anything else is said on a connection, and once: this component said something there already, or it was told |

  Scenario: Whoever forgot to keep the secret is told that
    Given a POST request to /_admin/apps/sign-in-forgotten/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                 | lookout@1.0.0           |
      | config.outside.provider.tcp              | provider.localhost:8789 |
      | config.outside.provider.user             | reader                  |
      | config.outside.provider.password.$secret | sign-in/never-kept      |
    And the request is executed
    And a 2nd ordered POST request to /sign-in-forgotten/main/sign-in
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | provider      |
      | by     | SCRAM-SHA-256 |
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | ended | there is no password for "reader" to sign in to "provider" with: the composition says it, or names a secret that is not kept here |

  # (The origin over HTTPS is any system here: its certificate is of an authority that only these tests know.)
  Scenario: A certificate of the operator's own authority is believed where the composition says so
    Given a PUT request to /_admin/apps/own-authority/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.lookout.artifact                | lookout@1.0.0         |
      | scopes.main.components.lookout.config.outside.ours.tcp | origin.localhost:8443 |
      | scopes.main.components.lookout.config.outside.ours.tls | own                   |
    And the request is executed
    And a 2nd ordered POST request to /own-authority/main/say
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | ours                                             |
      | say    | ["GET /_health HTTP/1.1", "host: localhost", ""] |
      | hear   | 15                                               |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response payload properties for 2nd ordered response are:
      | heard | HTTP/1.1 200 OK |

  Scenario: Where it does not say so, only authorities that browsers trust are believed
    Given a PUT request to /_admin/apps/public-authority/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.lookout.artifact                | lookout@1.0.0         |
      | scopes.main.components.lookout.config.outside.ours.tcp | origin.localhost:8443 |
      | scopes.main.components.lookout.config.outside.ours.tls | true                  |
    And the request is executed
    And a 2nd ordered POST request to /public-authority/main/say
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | ours |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 502
    And the response payload property error.message matches ^origin.localhost:8443\sis\sthere,\sbut\san\sencrypted\sconnection\sto\sit\sdoes\snot\scome\sabout.*$ for 2nd ordered response
