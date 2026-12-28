Feature: Goods leave a distribution center
  What a store or a customer waits for is found, picked, packed, loaded onto the truck that goes
  there and sent off. What is on the shelf is not always what the books say, and then somebody looks
  for the rest elsewhere, somebody counts, and a supervisor decides.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the floor command with the following properties:
      | command | mise exec -- node floor.mjs |
      | dir     | scenes                      |
      | timeout | 3m                          |

  Scenario: A shipment is picked, packed, loaded and sent off, and only then is it out of the books
    Given the floor command is run with 'open dc-out'
    And the floor command is run with 'ship dc-out S-1 coffee=5,mug=2'
    And the floor command is run with 'work dc-out devon --times 4'
    And a GET request to /dc-out/reno/stock/coffee
    And the request header authorization is 'Bearer key-dc-2718'
    And a 2nd ordered GET request to /dc-out/reno/stock/coffee
    And the request header authorization is 'Bearer key-dc-2718' for 2nd ordered request
    And a 3rd ordered GET request to /dc-out/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61' for 3rd ordered request
    When the request is executed
    And the floor command is run with 'depart dc-out devon D-1'
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties are:
      | total | 80 |
    And the floor command's output has the following properties:
      | left[0] | S-1            |
      | to      | Mission Street |
    And the response payload properties for 2nd ordered response are:
      | total | 75 |
    And the response payload properties for 3rd ordered response are:
      | state | on its way |

  Scenario: As many as are on a whole pallet go as that pallet, by somebody who may use the lift
    Given the floor command is run with 'open dc-whole --goods coffee'
    And the floor command is run with 'ship dc-whole S-1 coffee=40'
    And a GET request to /dc-whole/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61'
    When the floor command is run with 'work dc-whole rosa'
    And the request is executed
    Then the floor command's output has the following properties:
      | kind       | pick-pallet |
      | about.from | P-2         |
    And the response payload properties are:
      | state             | ready     |
      | parts[0].unit     | P-2       |
      | parts[0].quantity | 40        |
      | parts[1]          | undefined |

  Scenario: What is wanted and is only on pallets is brought down first
    Given the floor command is run with 'open dc-down --goods coffee'
    And the floor command is run with 'ship dc-down S-1 coffee=38'
    And a GET request to /dc-down/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61'
    And a 2nd ordered GET request to /dc-down/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61' for 2nd ordered request
    When the request is executed
    And the floor command is run with 'work dc-down rosa --times 1'
    And the 2nd ordered request is executed
    Then the response payload properties are:
      | lines[0].waiting | 8 |
    And the floor command's output has the following properties:
      | kind | refill |
    And the response payload properties for 2nd ordered response are:
      | lines[0].waiting | 0 |
      | lines[0].short   | 0 |

  Scenario: A shelf holds fewer than the books say: the rest is looked for elsewhere, and somebody is asked to count
    Given the floor command is run with 'open dc-fewer --goods coffee'
    And the floor command is run with 'ship dc-fewer S-1 coffee=10'
    And a GET request to /dc-fewer/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61'
    And a 2nd ordered GET request to /dc-fewer/reno/work
    And the request header authorization is 'Bearer key-planning-2f61' for 2nd ordered request
    When the floor command is run with 'work dc-fewer devon --quantity 4'
    And the request is executed
    And the 2nd ordered request is executed
    Then the floor command's output has the following properties:
      | kind   | pick |
      | picked | 4    |
    And the response payload properties are:
      | parts[0].quantity | 4 |
      | lines[0].waiting  | 6 |
    And the response payload properties for 2nd ordered response are:
      | open[0].kind | refill |
      | open[1].kind | count  |

  Scenario: What somebody counted changes nothing until a supervisor takes it over
    Given the floor command is run with 'open dc-count --goods mug'
    And a POST request to /dc-count/reno/counts
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | place | A-02 |
    And the request header authorization is 'Bearer key-dc-2718'
    And the request is executed
    And the floor command is run with 'work dc-count devon --quantity 17'
    And a 2nd ordered GET request to /dc-count/reno/stock/mug
    And the request header authorization is 'Bearer key-dc-2718' for 2nd ordered request
    And a 3rd ordered POST request to /dc-count/reno/differences/count-A-02-mug-M-1/accept
    And the request header authorization is 'Bearer key-dc-2718' for 3rd ordered request
    And a 4th ordered POST request to /dc-count/reno/differences/count-A-02-mug-M-1/accept
    And the request header authorization is 'Bearer key-dc-5772' for 4th ordered request
    And a 5th ordered GET request to /dc-count/reno/stock/mug
    And the request header authorization is 'Bearer key-dc-2718' for 5th ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | total | 20 |
    And the 3rd ordered response status code is 403
    And the 4th ordered response status code is 200
    And the response payload properties for 5th ordered response are:
      | total | 17 |

  Scenario: What is nowhere is short, and the shipment goes without it
    Given the floor command is run with 'open dc-short --goods mug'
    And the floor command is run with 'ship dc-short S-1 mug=25'
    And a GET request to /dc-short/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61'
    When the floor command is run with 'work dc-short devon --times 3'
    And the floor command is run with 'depart dc-short devon D-1'
    And the request is executed
    Then the floor command's output has the following properties:
      | left[0] | S-1 |
    And the response payload properties are:
      | state             | on its way |
      | parts[0].quantity | 20         |
      | lines[0].short    | 5          |

  Scenario: What waits to be brought down is not waited for once somebody says so
    Given the floor command is run with 'open dc-rest --goods coffee'
    And the floor command is run with 'ship dc-rest S-1 coffee=38'
    And the floor command is run with 'work dc-rest devon'
    And a GET request to /dc-rest/reno/shipments/S-1
    And the request header authorization is 'Bearer key-planning-2f61'
    And the request is executed
    And a 2nd ordered POST request to /dc-rest/reno/shipments/S-1/rest
    And the request header authorization is 'Bearer key-planning-2f61' for 2nd ordered request
    When the 2nd ordered request is executed
    Then the response payload properties are:
      | state            | picking |
      | lines[0].waiting | 8       |
    And the response payload properties for 2nd ordered response are:
      | state            | packing |
      | lines[0].waiting | 0       |
      | lines[0].without | 8       |

  Scenario: A shipment is not loaded onto a truck that goes somewhere else
    Given the floor command is run with 'open dc-door --goods mug'
    And the floor command is run with 'ship dc-door S-1 mug=2'
    And the floor command is run with 'work dc-door devon --times 2'
    And a GET request to /dc-door/reno/work
    And the request header authorization is 'Bearer key-planning-2f61'
    When the floor command is run with 'work dc-door devon --at D-2'
    And the request is executed
    Then the floor command's output has the following properties:
      | status | 409                                                                    |
      | said   | the truck at D-2 goes to Online orders, and this is for Mission Street |
    And the response payload properties are:
      | open[0].kind | load |

  Scenario: A truck does not leave with half a shipment, unless somebody says the rest stays
    Given the floor command is run with 'open dc-half'
    And the floor command is run with 'ship dc-half S-1 coffee=40,mug=2'
    And the floor command is run with 'work dc-half rosa --times 3'
    And a POST request to /dc-half/reno/work/load-S-1/done
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | code | D-1 |
    And the request header authorization is 'Bearer key-dc-2718'
    And the request is executed
    And a 2nd ordered POST request to /dc-half/reno/work/load-S-1/done
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | code | P-2 |
    And the request header authorization is 'Bearer key-dc-2718' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /dc-half/reno/doors/D-1/depart
    And the request header authorization is 'Bearer key-dc-2718' for 3rd ordered request
    And a 4th ordered POST request to /dc-half/reno/work/load-S-1/done
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | without | C-1001 |
    And the request header authorization is 'Bearer key-dc-2718' for 4th ordered request
    And a 5th ordered POST request to /dc-half/reno/doors/D-1/depart
    And the request header authorization is 'Bearer key-dc-2718' for 5th ordered request
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 3rd ordered response status code is 409
    And the response payload properties for 3rd ordered response are:
      | error.message | S-1 is not all on it: C-1001 is missing |
    And the response payload properties for 5th ordered response are:
      | left[0]  | S-1       |
      | units[0] | P-2       |
      | units[1] | undefined |

  Scenario: What does not belong to a shipment is not loaded with it
    Given the floor command is run with 'open dc-stray'
    And the floor command is run with 'ship dc-stray S-1 mug=2'
    And the floor command is run with 'work dc-stray devon --times 2'
    And a POST request to /dc-stray/reno/work/load-S-1/done
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | code | D-1 |
    And the request header authorization is 'Bearer key-dc-2718'
    And the request is executed
    And a 2nd ordered POST request to /dc-stray/reno/work/load-S-1/done
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | code | P-2 |
    And the request header authorization is 'Bearer key-dc-2718' for 2nd ordered request
    When the 2nd ordered request is executed
    Then the 2nd ordered response status code is 409
    And the response payload properties for 2nd ordered response are:
      | error.message | P-2 does not go with S-1 |
