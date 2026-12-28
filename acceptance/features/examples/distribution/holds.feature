Feature: A batch that may not be sent
  Something is wrong with a batch: anybody on the floor who sees it puts it on hold. From then on none
  of it is found for a shipment, what is on its way to the door is taken aside and replaced, and what
  has left already is listed with where it went, so that it is stopped there.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the floor command with the following properties:
      | command | mise exec -- node floor.mjs |
      | dir     | scenes                      |
      | timeout | 3m                          |

  Scenario: Nothing of a batch on hold is found for a shipment: the next one is brought down
    Given the floor command is run with 'open dc-next --goods coffee'
    And the floor command is run with 'hold dc-next devon coffee K-11'
    And a GET request to /dc-next/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61'
    When the floor command is run with 'ship dc-next S-1 coffee=5'
    And the floor command is run with 'work dc-next rosa'
    And the request is executed
    Then the floor command's output has the following properties:
      | kind       | refill |
      | about.from | P-2    |
    And the response payload properties are:
      | parts[0].batch    | K-12      |
      | parts[0].quantity | 5         |
      | parts[1]          | undefined |

  Scenario: What was picked already is taken aside, and the shipment gets another batch
    Given the floor command is run with 'open dc-aside --goods coffee'
    And the floor command is run with 'ship dc-aside S-1 coffee=5'
    And the floor command is run with 'work dc-aside devon'
    And a GET request to /dc-aside/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61'
    And a 2nd ordered GET request to /dc-aside/reno/work
    And the request header authorization is 'Bearer key-planning-2f61' for 2nd ordered request
    When the floor command is run with 'hold dc-aside devon coffee K-11'
    And the floor command is run with 'work dc-aside devon'
    And the request is executed
    And the 2nd ordered request is executed
    Then the floor command's output has the following properties:
      | kind     | set-aside |
      | about.to | Q-01      |
    And the response payload properties are:
      | state            | picking   |
      | parts[0]         | undefined |
      | lines[0].waiting | 5         |
    And the response payload properties for 2nd ordered response are:
      | open[0].kind | refill    |
      | open[1]      | undefined |

  Scenario: What is on a truck already is taken off before it leaves
    Given the floor command is run with 'open dc-off'
    And the floor command is run with 'ship dc-off S-1 coffee=5,mug=2'
    And the floor command is run with 'work dc-off devon --times 4'
    And the floor command is run with 'hold dc-off devon mug M-1'
    And a POST request to /dc-off/reno/doors/D-1/off
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | code | C-1001 |
    And the request header authorization is 'Bearer key-dc-2718'
    And a 2nd ordered GET request to /dc-off/reno/pallets/C-1001
    And the request header authorization is 'Bearer key-planning-2f61' for 2nd ordered request
    When the floor command is run with 'depart dc-off devon D-1'
    And the request is executed
    And the 2nd ordered request is executed
    Then the floor command's output has the following properties:
      | status | 409                                                                          |
      | said   | C-1001 holds batch M-1 of Stoneware Mug, which is on hold: take it off first |
    And the response payload properties are:
      | to | Q-01 |
    And the response payload properties for 2nd ordered response are:
      | at | Q-01 |

  Scenario: What has left already is listed, with the truck and where it went
    Given the floor command is run with 'open dc-gone --goods coffee'
    And the floor command is run with 'ship dc-gone S-1 coffee=5'
    And the floor command is run with 'work dc-gone devon --times 3'
    And the floor command is run with 'depart dc-gone devon D-1'
    And a GET request to /dc-gone/reno/doors
    And the request header authorization is 'Bearer key-dc-2718'
    And a 2nd ordered GET request to /dc-gone/reno/issues
    And the request header authorization is 'Bearer key-dc-6180' for 2nd ordered request
    When the floor command is run with 'hold dc-gone rosa coffee K-11'
    And the request is executed
    And the 2nd ordered request is executed
    Then the response payload properties are:
      | missed[0].shipment | S-1            |
      | missed[0].to       | Mission Street |
      | missed[0].batch    | K-11           |
      | missed[0].quantity | 5              |
    And the response payload properties for 2nd ordered response are:
      | issues[0].team | Stock control |

  Scenario: Anybody puts a batch on hold, and only a supervisor lets it go again
    Given the floor command is run with 'open dc-free --goods mug'
    And the floor command is run with 'hold dc-free devon mug M-1'
    And a POST request to /dc-free/reno/holds/free
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | sku   | mug |
      | batch | M-1 |
    And the request header authorization is 'Bearer key-dc-2718'
    And a 2nd ordered GET request to /dc-free/reno/holds
    And the request header authorization is 'Bearer key-dc-2718' for 2nd ordered request
    And a 3rd ordered POST request to /dc-free/reno/holds/free
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku   | mug |
      | batch | M-1 |
    And the request header authorization is 'Bearer key-dc-5772' for 3rd ordered request
    And a 4th ordered GET request to /dc-free/reno/holds
    And the request header authorization is 'Bearer key-dc-2718' for 4th ordered request
    When the request is executed
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the response status code is 403
    And the response payload properties for 2nd ordered response are:
      | batches["mug M-1"].batch | M-1 |
    And the 3rd ordered response status code is 200
    And the response payload properties for 4th ordered response are:
      | batches["mug M-1"] | undefined |
