Feature: A component is connected to a system that does not speak HTTP
  A database, a mail server and a log each have a language of their own. A component that knows it asks the host for a
  connection, says something and hears what comes back. Where to is the composition's to say: the component names a
  system, and is connected there and nowhere else. A connection lasts for as long as the component handles that one
  request. What is said on it is nothing appd knows to be done once, so a record connects to nobody, and neither does a
  device that is cut off.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |

  # (The payment provider is any system here: it is spoken to by hand, one line after the other.)
  Scenario: It says something and hears what comes back
    Given a POST request to /_admin/apps/line-heard/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                    | lookout@1.0.0           |
      | config.outside.provider.tcp | provider.localhost:8789 |
    And the request is executed
    And a 2nd ordered POST request to /line-heard/main/say
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | provider                      |
      | say    | ["GET /_health HTTP/1.0", ""] |
      | hear   | 15                            |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response payload properties for 2nd ordered response are:
      | heard | HTTP/1.1 200 OK |

  Scenario: An address that its composition does not name is not connected to
    Given a POST request to /_admin/apps/line-elsewhere/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                    | lookout@1.0.0           |
      | config.outside.provider.tcp | provider.localhost:8789 |
    And the request is executed
    And a 2nd ordered POST request to /line-elsewhere/main/say
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | provider       |
      | at     | 127.0.0.1:8786 |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 403
    And the response payload property error.message matches ^"provider".may.not.be.connected.to.at.127.0.0.1:8786:.the.composition.says.where,.in."hosts"$ for 2nd ordered response

  Scenario: A system that names its own members is connected to at those its composition allows
    Given a POST request to /_admin/apps/line-members/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                      | lookout@1.0.0        |
      | config.outside.provider.tcp   | 127.0.0.1:9          |
      | config.outside.provider.hosts | ["*.localhost:8789"] |
    And the request is executed
    And a 2nd ordered POST request to /line-members/main/say
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | provider                      |
      | at     | provider.localhost:8789       |
      | say    | ["GET /_health HTTP/1.0", ""] |
      | hear   | 15                            |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response payload properties for 2nd ordered response are:
      | heard | HTTP/1.1 200 OK |

  Scenario: A system its composition does not have is not there
    Given a POST request to /_admin/apps/line-unknown/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact | lookout@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /line-unknown/main/say
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | provider |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 503
    And the response payload properties for 2nd ordered response are:
      | error.message | no system "provider" is configured for this component: its composition says where one is, in "outside" |

  Scenario: Whoever asked is told that the system does not answer
    Given a POST request to /_admin/apps/line-silent/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                | lookout@1.0.0 |
      | config.outside.away.tcp | 127.0.0.1:9   |
    And the request is executed
    And a 2nd ordered POST request to /line-silent/main/say
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | away |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 504
    And the response payload properties for 2nd ordered response are:
      | error.message | "away" does not answer at 127.0.0.1:9 |

  Scenario: More than is taken in at once is not read
    Given a POST request to /_admin/apps/line-much/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                    | lookout@1.0.0           |
      | config.outside.provider.tcp | provider.localhost:8789 |
    And the request is executed
    And a 2nd ordered POST request to /line-much/main/say
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | provider                      |
      | say    | ["GET /_health HTTP/1.0", ""] |
      | hear   | 99000000                      |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 502
    And the response payload properties for 2nd ordered response are:
      | error.message | 99000000 bytes of "provider" are more than are read at once (4000000) |

  Scenario: A record connects to nobody
    Given a POST request to /_admin/apps/line-record/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                    | lookout@1.0.0           |
      | config.outside.provider.tcp | provider.localhost:8789 |
    And the request is executed
    And a 2nd ordered POST request to /line-record/main/say
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | system | provider |
      | within | true     |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 502
    And the response payload properties for 2nd ordered response are:
      | error.message | an entity asks nothing of the outside: the component does, before or after |

  Scenario: A device that is cut off connects to nobody, and says so
    Given a PUT request to /_admin/apps/line-cut/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.lookout.artifact                    | roaming-lookout@1.0.0   |
      | scopes.main.components.lookout.config.outside.provider.tcp | provider.localhost:8789 |
    And the request is executed
    And a PUT request to /_edge/nodes/line-cut-1 on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | line-cut        |
      | scopes | ["main"]        |
    And the request is executed on edge
    And the appd command is run with 'enrol line-cut line-cut-1 --node http://127.0.0.1:8790 --scopes main'
    And a 2nd ordered POST request to /_edge/nodes/line-cut-1/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/line-cut-1/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@line-cut-1/line-cut/main/say on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | system | provider |
    When the 4th ordered request is executed on edge
    Then the 4th ordered response status code is 503 on edge
    And the response payload properties for 4th ordered response on edge are:
      | error.code    | OFFLINE                                  |
      | error.message | only the origin asks "provider" anything |
