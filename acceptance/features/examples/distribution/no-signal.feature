Feature: A distribution center goes on with no connection
  Half of the building has no signal, and the line out of it can be cut. A handheld has its next pieces
  of work with it. A machine in the building decides for everybody in it while the origin is out of
  reach. Trucks leave all the same, and nobody has to do anything again afterwards.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the floor command with the following properties:
      | command | mise exec -- node floor.mjs |
      | dir     | scenes                      |
      | timeout | 3m                          |

  Scenario: Somebody with no signal picks, packs, loads and sends the truck off
    Given the floor command is run with 'open dc-dark --handhelds devon'
    And the floor command is run with 'ship dc-dark S-1 coffee=5,mug=2'
    And the floor command is run with 'signal dc-dark devon --off'
    And the floor command is run with 'work dc-dark devon --times 4 --handheld'
    And the floor command is run with 'depart dc-dark devon D-1 --handheld'
    And a GET request to /dc-dark/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61'
    And the request is executed
    And a 2nd ordered GET request to /dc-dark/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61' for 2nd ordered request
    And a 3rd ordered GET request to /dc-dark/reno/stock/coffee
    And the request header authorization is 'Bearer key-planning-2f61' for 3rd ordered request
    And a 4th ordered GET request to /_admin/apps/dc-dark/claims
    When the floor command is run with 'signal dc-dark devon --on'
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the response payload properties are:
      | state | picking |
    And the response payload properties for 2nd ordered response are:
      | state | on its way |
    And the response payload properties for 3rd ordered response are:
      | total | 75 |
    And the response payload properties for 4th ordered response are:
      | claims[0] | undefined |

  Scenario: A batch was put on hold while a handheld had no signal: its truck is listed as soon as there is one
    Given the floor command is run with 'open dc-missed --goods coffee --handhelds devon'
    And the floor command is run with 'ship dc-missed S-1 coffee=5'
    And the floor command is run with 'signal dc-missed devon --off'
    And the floor command is run with 'hold dc-missed rosa coffee K-11'
    And the floor command is run with 'work dc-missed devon --times 3 --handheld'
    And the floor command is run with 'depart dc-missed devon D-1 --handheld'
    And a GET request to /dc-missed/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61'
    And a 2nd ordered GET request to /dc-missed/reno/doors
    And the request header authorization is 'Bearer key-planning-2f61' for 2nd ordered request
    And a 3rd ordered GET request to /_admin/apps/dc-missed/claims
    When the floor command is run with 'signal dc-missed devon --on'
    And the request is executed
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties are:
      | state | on its way |
    And the response payload properties for 2nd ordered response are:
      | missed[0].shipment | S-1            |
      | missed[0].batch    | K-11           |
      | missed[0].to       | Mission Street |
    And the response payload properties for 3rd ordered response are:
      | claims[0] | undefined |

  Scenario: Two people out of reach of everything do the same pick: one counts, and a person is told
    Given the floor command is run with 'open dc-both --goods mug --handhelds rosa,devon'
    And the floor command is run with 'ship dc-both S-1 mug=5'
    And the floor command is run with 'signal dc-both devon rosa --off'
    And the floor command is run with 'work dc-both devon --handheld'
    And the floor command is run with 'work dc-both rosa --handheld'
    And a GET request to /dc-both/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61'
    And a 2nd ordered GET request to /_admin/apps/dc-both/claims
    When the floor command is run with 'signal dc-both devon rosa --on'
    And the request is executed
    And the 2nd ordered request is executed
    Then the response payload properties are:
      | parts[0].quantity | 5         |
      | parts[1]          | undefined |
    And the response payload properties for 2nd ordered response are:
      | claims[0].subject | staff_9c41d2a7e05b38f6 |
      | claims[0].reason  | that is already done   |
      | claims[1].reason  | that is already done   |
      | claims[2]         | undefined              |

  Scenario: With the way out of the building gone, nobody is given what somebody else has
    Given the floor command is run with 'open dc-inside --building --handhelds devon,rosa'
    And the floor command is run with 'ship dc-inside S-1 coffee=5,mug=2'
    And the floor command is run with 'signal dc-inside building devon rosa --off'
    And a GET request to /dc-inside/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61'
    And a 2nd ordered GET request to /_admin/apps/dc-inside/claims
    When the floor command is run with 'work dc-inside devon --handheld'
    And the floor command is run with 'work dc-inside rosa --handheld'
    And the floor command is run with 'signal dc-inside building devon rosa --on'
    And the request is executed
    And the 2nd ordered request is executed
    Then the floor command's output has the following properties:
      | signal | on |
    And the response payload properties are:
      | state             | packing |
      | parts[0].quantity | 5       |
      | parts[1].quantity | 2       |
    And the response payload properties for 2nd ordered response are:
      | claims[0] | undefined |

  Scenario: A hold set in the building reaches the door though the way out is gone
    Given the floor command is run with 'open dc-heard --goods mug --building --handhelds devon,rosa'
    And the floor command is run with 'ship dc-heard S-1 mug=2'
    And the floor command is run with 'signal dc-heard building devon rosa --off'
    And the floor command is run with 'work dc-heard devon --times 3 --handheld'
    And the floor command is run with 'hold dc-heard rosa mug M-1 --handheld'
    When the floor command is run with 'depart dc-heard devon D-1 --handheld'
    Then the floor command's output has the following properties:
      | status | 409 |
    And the floor command's output has a line matching '"said": "C-\d+ holds batch M-1 of Stoneware Mug, which is on hold: take it off first"'
