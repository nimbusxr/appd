Feature: A certificate, and whom to believe, change while everything runs
  A bank, an authority or a partner lets in whoever shows a certificate that it knows, and a company's own systems show one from
  an authority that no browser has heard of. Certificates run out, so both change, and nobody closes the shop for it: the next
  question goes out with the new one. What would not work is refused when somebody hands it over, and what was there stays.
  An answer says whose certificate it is and until when, and never what its key is.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 2m                                      |

  # (The archive in https.cfg says whose certificate it was shown.)
  Scenario: A certificate is changed while somebody asks all the time, and not one question fails
    Given the appd command is run with 'secret made-up/certificate-renewed --file acceptance/keys/certificates/library.pem'
    And a POST request to /_admin/apps/certificate-renewed/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                   | lookout@1.0.0                 |
      | config.outside.archive.url                 | https://origin.localhost:8446 |
      | config.outside.archive.tls                 | own                           |
      | config.outside.archive.certificate.$secret | made-up/certificate-renewed   |
    And the request is executed
    And a 2nd ordered POST request to /certificate-renewed/main/ask
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | archive |
      | path   | /       |
    And the 2nd ordered request is executed
    When the helper command is run with 'overlap acceptance/features/appd/connections/asks-for-long.json acceptance/keys/certificates/renew.json'
    Then the response payload properties for 2nd ordered response are:
      | who | the library |
    # Two thousand questions, one after the other: the certificate was another one before they were over, and the last was asked with that.
    And the helper command's output has the following properties:
      | answered[0]                  | second                               |
      | second.body.certificate.name | the library with its new certificate |
      | first.status                 | 201                                  |
      | first.body.who               | the library with its new certificate |

  Scenario Outline: A certificate <that> is refused by the command, and the one that was there stays
    Given the appd command is run with 'secret made-up/<app> --file acceptance/keys/certificates/library.pem'
    And a POST request to /_admin/apps/<app>/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                   | lookout@1.0.0                 |
      | config.outside.archive.url                 | https://origin.localhost:8446 |
      | config.outside.archive.tls                 | own                           |
      | config.outside.archive.certificate.$secret | made-up/<app>                 |
    And the request is executed
    And a 2nd ordered POST request to /<app>/main/ask
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | archive |
      | path   | /       |
    When the appd command is run with 'secret made-up/<app> --file <file>'
    And the 2nd ordered request is executed
    Then the appd command's exit code is 1
    And the appd command's error output contains '<why>'
    And the response payload properties for 2nd ordered response are:
      | who | the library |

    Examples:
      | that             | app                 | file                                             | why                                                                                                                          |
      | that has run out | certificate-run-out | acceptance/keys/certificates/library-run-out.pem | the secret "made-up/certificate-run-out" stays as it was: the certificate of the library: it ran out on 2026-02-01T00:00:00Z |
      | without its key  | certificate-no-key  | acceptance/keys/certificates/let-in.pem          | the secret "made-up/certificate-no-key" stays as it was: there is a certificate in it, and no key                            |

  Scenario: The certificate that was there before is there again when somebody asks for it back
    Given the appd command is run with 'secret made-up/certificate-back --file acceptance/keys/certificates/library.pem'
    And the appd command is run with 'secret made-up/certificate-back --file acceptance/keys/certificates/library-renewed.pem'
    And a POST request to /_admin/apps/certificate-back/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                   | lookout@1.0.0                 |
      | config.outside.archive.url                 | https://origin.localhost:8446 |
      | config.outside.archive.tls                 | own                           |
      | config.outside.archive.certificate.$secret | made-up/certificate-back      |
    And the request is executed
    And a 2nd ordered POST request to /certificate-back/main/ask
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | archive |
      | path   | /       |
    When the appd command is run with 'secret made-up/certificate-back --back'
    And the 2nd ordered request is executed
    Then the appd command's exit code is 0
    And the response payload properties for 2nd ordered response are:
      | who | the library |

  # (It is in order, and from an authority that the archive does not go by. So the command takes it, and the archive does not.)
  Scenario: A new certificate that the system does not let in is followed by the one before, and nobody is refused
    Given the appd command is run with 'secret made-up/certificate-unknown --file acceptance/keys/certificates/library.pem'
    And a POST request to /_admin/apps/certificate-unknown/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                   | lookout@1.0.0                 |
      | config.outside.archive.url                 | https://origin.localhost:8446 |
      | config.outside.archive.tls                 | own                           |
      | config.outside.archive.certificate.$secret | made-up/certificate-unknown   |
    And the request is executed
    When the helper command is run with 'during /certificate-unknown/main/ask who --body {"system":"archive","path":"/"} --do "appd secret made-up/certificate-unknown --file acceptance/keys/certificates/another.pem"'
    Then the helper command's output has the following properties:
      | not[0]          | undefined   |
      | before.who[0]   | the library |
      | before.who[1]   | undefined   |
      | after.status[0] | 201         |
      | after.status[1] | undefined   |
      | after.who[0]    | the library |
      | after.who[1]    | undefined   |

  Scenario: A system that does not speak HTTP is shown a certificate too
    Given the appd command is run with 'secret made-up/certificate-line --file acceptance/keys/certificates/library.pem'
    And a POST request to /_admin/apps/certificate-line/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                   | lookout@1.0.0            |
      | config.outside.archive.tcp                 | origin.localhost:8446    |
      | config.outside.archive.tls                 | own                      |
      | config.outside.archive.certificate.$secret | made-up/certificate-line |
    And the request is executed
    And a 2nd ordered POST request to /certificate-line/main/say
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | archive                |
      | say    | ["GET / HTTP/1.0", ""] |
      | hear   | 15                     |
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | heard | HTTP/1.1 200 OK |

  Scenario Outline: A system that wants to be shown a certificate, and is shown none, is no riddle to whoever asked it <how>
    Given a POST request to /_admin/apps/<app>/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                    | lookout@1.0.0 |
      | config.outside.archive.<is> | <at>          |
      | config.outside.archive.tls  | own           |
    And the request is executed
    And a 2nd ordered POST request to /<app>/main/<asks>
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | archive                |
      | path   | /                      |
      | say    | ["GET / HTTP/1.0", ""] |
      | hear   | 15                     |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 502
    And the response payload properties for 2nd ordered response match:
      | error.message | no encrypted connection to "archive" comes about.*: it wants to be shown a certificate, and the composition has none for it: .* |

    Examples:
      | how       | app                   | is  | at                            | asks |
      | over HTTP | certificate-lacks     | url | https://origin.localhost:8446 | ask  |
      | on a line | certificate-lacks-tcp | tcp | origin.localhost:8446         | say  |

  Scenario: An authority of the operator's own is added while everything runs, and its systems are believed from then on
    Given a POST request to /_admin/apps/authority-added/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                   | lookout@1.0.0                 |
      | config.outside.another.url | https://origin.localhost:8447 |
      | config.outside.another.tls | own                           |
    And the request is executed
    And a 2nd ordered POST request to /authority-added/main/ask
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | another |
      | path   | /       |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /authority-added/main/ask
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | system | another |
      | path   | /       |
    When the appd command is run with 'authority add acceptance/keys/certificates/another-authority.pem --name another'
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 502
    And the response payload properties for 2nd ordered response are:
      | error.message | no encrypted connection to "another" comes about: its certificate is from none of your own authorities: `appd authorities` lists them, and `appd authority add <file>` adds one |
    And the appd command's exit code is 0
    And the 3rd ordered response status code is 201

  @building
  Scenario: A server in a building shows the certificate that was set on it, though the building's line is down
    Given the building service with the following properties:
      | url | http://127.0.0.1:8773 |
    And a POST request to /_admin/apps/certificate-here/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact               | roaming-lookout@1.0.0 |
      | config.outside.archive | {}                    |
    And the request is executed
    And the appd command is run with 'enrol certificate-here default --node http://127.0.0.1:8773 --scopes main --asks archive'
    And a POST request to /_edge/nodes/default/sync on building
    And the request is executed on building
    And a 2nd ordered POST request to /_edge/nodes/default/link on building
    And a request payload using an application/json empty content template for 2nd ordered request on building
    And the request payload properties for 2nd ordered request on building are:
      | up | false |
    And the 2nd ordered request is executed on building
    And a 3rd ordered POST request to /certificate-here/main/ask on building
    And a request payload using an application/json empty content template for 3rd ordered request on building
    And the request payload properties for 3rd ordered request on building are:
      | system | archive |
      | path   | /       |
    When the 3rd ordered request is executed on building
    Then the response payload properties for 3rd ordered response on building are:
      | who | the counter |
