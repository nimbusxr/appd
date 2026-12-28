Feature: A device is given what its conditions allow, and holds to them with no connection
  A device is sent the components that may be on it, and only those. While it cannot reach the
  origin it asks a component's conditions itself, of the component that answers them if that is
  on the device too, and otherwise goes by the origin's last word. When it is back, the origin
  asks again before anything done there counts. A device the operator removes is given nothing
  more and lets go of what it had, and one that never comes back stops by itself. In each of
  these there is a tablet the operator registered and a phone that is somebody's own; "steps"
  is only for registered devices, and only robin may use it.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 3m                |

  @asvs:8.3.1
  Scenario: Somebody's own phone is not sent a component for registered devices, or told of it
    Given the scene command is run with 'guarded.mjs given-phone'
    And a GET request to /_edge/nodes/given-phone-phone on edge
    And a 2nd ordered GET request to /@given-phone-phone/given-phone/main/steps on edge
    And the request header x-subject is "robin" for 2nd ordered request on edge
    And a 3rd ordered GET request to /@given-phone-phone/given-phone/main/board/about on edge
    When the request is executed on edge
    And the 2nd ordered request is executed on edge
    And the 3rd ordered request is executed on edge
    Then the response payload properties for response on edge are:
      | link          | down                                      |
      | components[0] | main/board roaming-board@1.0.0            |
      | components[1] | main/house-device registered-device@1.0.0 |
      | components[2] | main/may-count doorkeeper@1.0.0           |
      | components[3] | undefined                                 |
    And the response payload property error.code is "NO_ROUTE" for 2nd ordered response on edge
    And the 3rd ordered response status code is 200 on edge

  Scenario: A registered device has a component ready before anyone has signed in
    Given the scene command is run with 'guarded.mjs given-ready'
    And a GET request to /_edge/nodes/given-ready-tablet on edge
    When the request is executed on edge
    Then the response payload properties for response on edge are:
      | link          | down                           |
      | components[3] | main/steps guarded-steps@1.0.0 |

  Scenario: With no connection, a device lets in someone the condition holds for
    Given the scene command is run with 'guarded.mjs given-robin'
    And a POST request to /@given-robin-tablet/given-robin/main/steps on edge
    And the request header x-subject is "robin" for request on edge
    When the request is executed on edge
    Then the response status code is 201 on edge
    And the response header x-appd-offline is '"true"' for response on edge

  @asvs:8.2.1
  Scenario: With no connection, a device refuses someone the condition does not hold for
    Given the scene command is run with 'guarded.mjs given-kim'
    And a POST request to /@given-kim-tablet/given-kim/main/steps on edge
    And the request header x-subject is "kim" for request on edge
    When the request is executed on edge
    Then the response status code is 403 on edge
    And the response payload property error.code is "NOT_ALLOWED" for response on edge

  Scenario: Where what answers is not on the device, the origin's last yes counts
    Given the scene command is run with 'guarded.mjs given-word --answers distant-doorkeeper --seen robin'
    And a POST request to /@given-word-tablet/given-word/main/steps on edge
    And the request header x-subject is "robin" for request on edge
    When the request is executed on edge
    Then the response status code is 201 on edge
    And the response header x-appd-offline is '"true"' for response on edge

  Scenario: A device knows somebody from their first answer on, and they wait for nothing but that
    When the scene command is run with 'line.mjs first given-first'
    Then the scene command's output has the following properties:
      | first       | 200            |
      | waited      | ["GET /steps"] |
      | then.status | 201            |
      | then.by     | the device     |

  Scenario: Where what answers is not on the device, someone the origin never said yes for is refused
    Given the scene command is run with 'guarded.mjs given-never --answers distant-doorkeeper --seen robin'
    And a POST request to /@given-never-tablet/given-never/main/steps on edge
    And the request header x-subject is "kim" for request on edge
    When the request is executed on edge
    Then the response status code is 403 on edge
    And the response payload property error.code is "NOT_ALLOWED" for response on edge

  @asvs:8.3.1 @asvs:8.3.2
  Scenario: What someone did offline does not count once the condition no longer holds for them, and is kept
    Given the scene command is run with 'guarded.mjs given-fired'
    And a POST request to /@given-fired-tablet/given-fired/main/steps on edge
    And the request header x-subject is "robin" for request on edge
    And the request is executed on edge
    And a PUT request to /_admin/apps/given-fired/scopes/main/components/may-count
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact     | doorkeeper@1.0.0 |
      | config.allow | ["kim"]          |
    And the request is executed
    And a 2nd ordered POST request to /_edge/nodes/given-fired-tablet/link on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | up | true |
    And a 2nd ordered GET request to /given-fired/main/steps
    And the request header x-subject is "kim" for 2nd ordered request
    And a 3rd ordered GET request to /_admin/apps/given-fired/claims
    When the 2nd ordered request is executed on edge
    And the helper command is run with 'until http://127.0.0.1:8790/_edge/nodes/given-fired-tablet outbox.refused=1 --within 20'
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response status code is 201 on edge
    And the response payload properties for 2nd ordered response are:
      | first | 0 |
    And the response payload properties for 3rd ordered response are:
      | claims[0].subject | robin                                            |
      | claims[0].reason  | this is not for whoever is asking, as things are |
      | claims[1]         | undefined                                        |

  Scenario: A device the operator removes is given nothing more, and deletes what it had
    Given the scene command is run with 'guarded.mjs given-lost'
    And a POST request to /@given-lost-tablet/given-lost/main/steps on edge
    And the request header x-subject is "robin" for request on edge
    And the request is executed on edge
    And the appd command is run with 'unenrol given-lost given-lost-tablet'
    And a 2nd ordered POST request to /_edge/nodes/given-lost-tablet/link on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | up | true |
    And a 3rd ordered GET request to /@given-lost-tablet/given-lost/main/board/about on edge
    And a GET request to /_admin/apps/given-lost/claims
    When the 2nd ordered request is executed on edge
    And the helper command is run with 'until http://127.0.0.1:8790/_edge/nodes/given-lost-tablet shut=REMOVED outbox.pending=0 outbox.refused=0 --within 20'
    And the 3rd ordered request is executed on edge
    And the request is executed
    Then the helper command's output has the following properties:
      | shut          | REMOVED   |
      | generation    | null      |
      | components[0] | undefined |
      | entities[0]   | undefined |
    And the 3rd ordered response status code is 403 on edge
    And the response payload property error.code is "REMOVED" for 3rd ordered response on edge
    And the response payload properties are:
      | claims[0].reason | made on a device the operator has removed since |

  @asvs:8.3.2
  Scenario: A registered device that does not come back stops answering, and goes on once it has
    Given the scene command is run with 'guarded.mjs given-gone --alone 6000'
    And a GET request to /@given-gone-tablet/given-gone/main/board/about on edge
    And the request is executed on edge
    And the helper command is run with 'until http://127.0.0.1:8790/_edge/nodes/given-gone-tablet shut=LOCKED --within 20'
    And a 2nd ordered GET request to /@given-gone-tablet/given-gone/main/board/about on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/given-gone-tablet/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | true |
    When the 3rd ordered request is executed on edge
    And the helper command is run with 'until http://127.0.0.1:8790/_edge/nodes/given-gone-tablet shut=null --within 20'
    Then the response status code is 200 on edge
    And the 2nd ordered response status code is 503 on edge
    And the response payload property error.code is "LOCKED" for 2nd ordered response on edge
    And the helper command's output has the following properties:
      | shut          | null                           |
      | components[3] | main/steps guarded-steps@1.0.0 |

  @asvs:8.3.1
  Scenario: Whoever asks for a device's components without signing for it is given none
    Given a PUT request to /_admin/apps/given-unsigned/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact | roaming-board@1.0.0 |
    And the request is executed
    And a 2nd ordered POST request to /given-unsigned/_edge/bundle
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | enrolled | true |
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 401
    And the response payload properties for 2nd ordered response are:
      | error.code | UNSIGNED  |
      | payload    | undefined |

  @asvs:12.2.1 @asvs:12.3.2
  Scenario: A device talks to the origin over HTTPS
    Given a PUT request to /_admin/apps/given-https/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact | roaming-board@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/given-https on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin    | ${sys:https.url}   |
      | app       | given-https        |
      | authority | keys/authority.pem |
    And a 2nd ordered GET request to /@given-https/given-https/main/board/about on edge
    When the request is executed on edge
    And the 2nd ordered request is executed on edge
    Then the response payload properties for response on edge are:
      | link          | up                             |
      | problem       | null                           |
      | components[0] | main/board roaming-board@1.0.0 |
    And the 2nd ordered response status code is 200 on edge

  @asvs:12.3.2 @authority
  Scenario: An edge server believes the authority it was started with, and no node on it another
    Given the told service with the following properties:
      | url | ${sys:told.url} |
    And the untold service with the following properties:
      | url | ${sys:untold.url} |
    And a PUT request to /_admin/apps/given-server/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact | roaming-board@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/given-server on told
    And a request payload using an application/json empty content template for request on told
    And the request payload properties for request on told are:
      | origin | ${sys:https.url} |
      | app    | given-server     |
    And a PUT request to /_edge/nodes/given-server on untold
    And a request payload using an application/json empty content template for request on untold
    And the request payload properties for request on untold are:
      | origin | ${sys:https.url} |
      | app    | given-server     |
    And a 2nd ordered PUT request to /_edge/nodes/given-server-insists on untold
    And a request payload using an application/json empty content template for 2nd ordered request on untold
    And the request payload properties for 2nd ordered request on untold are:
      | origin    | ${sys:https.url}   |
      | app       | given-server       |
      | authority | keys/authority.pem |
    When the request is executed on told
    And the request is executed on untold
    And the 2nd ordered request is executed on untold
    Then the response payload properties for response on told are:
      | link          | up                             |
      | components[0] | main/board roaming-board@1.0.0 |
    And the response payload properties for response on untold are:
      | link          | down      |
      | components[0] | undefined |
    And the 2nd ordered response status code is 400 on untold
    And the response payload property error.code is "BAD_NODE" for 2nd ordered response on untold

  # (Not with the profile "server": that one is started with the authority.)
  @asvs:12.3.2 @device
  Scenario: A device takes nothing from an origin whose certificate it cannot trust
    Given a PUT request to /_admin/apps/given-forged/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.board.artifact | roaming-board@1.0.0 |
    And the request is executed
    And a PUT request to /_edge/nodes/given-forged on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:https.url} |
      | app    | given-forged     |
    When the request is executed on edge
    Then the response payload properties for response on edge are:
      | link          | down      |
      | generation    | null      |
      | components[0] | undefined |
    And the response payload property problem matches .*invalid.peer.certificate.* for response on edge

  @asvs:12.2.1
  Scenario: A device does not talk to another machine without encryption
    Given a PUT request to /_edge/nodes/given-plain on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | http://192.0.2.10:8787 |
      | app    | given-plain            |
    When the request is executed on edge
    Then the response status code is 409 on edge
    And the response payload property error.message matches .*plain.HTTP.* for response on edge
