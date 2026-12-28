Feature: Goods come into a distribution center
  A supplier says beforehand what is on a truck, pallet by pallet. Each is scanned as it comes off,
  put away whole by somebody who may use the lift, and from there the shelves people pick from are
  filled. (examples/distribution, and design.md there for what each step rests on.)

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the floor command with the following properties:
      | command | mise exec -- node floor.mjs |
      | dir     | scenes                      |
      | timeout | 3m                          |

  Scenario: A pallet is in stock where it was put, not where it was meant to go
    Given the floor command is run with 'open dc-put --empty'
    And a POST request to /dc-put/reno/pallets/received
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | code | P-3 |
    And the request header authorization is 'Bearer key-dc-2718'
    And a 2nd ordered GET request to /dc-put/reno/pallets/P-3
    And the request header authorization is 'Bearer key-dc-2718' for 2nd ordered request
    When the request is executed
    And the floor command is run with 'work dc-put rosa --at F-05'
    And the 2nd ordered request is executed
    Then the response payload properties are:
      | to | F-01 |
    And the floor command's output has the following properties:
      | kind  | put-away |
      | place | F-05     |
    And the response payload properties for 2nd ordered response are:
      | at             | F-05 |
      | goods[0].batch | M-1  |
      | goods[0].count | 20   |

  Scenario: What came is what was counted at the dock, and the delivery keeps the difference
    Given the floor command is run with 'open dc-counted --empty'
    And a POST request to /dc-counted/reno/pallets/received
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | code     | P-1 |
      | quantity | 38  |
      | damaged  | 3   |
    And the request header authorization is 'Bearer key-dc-2718'
    And a 2nd ordered GET request to /dc-counted/reno/deliveries/T-1
    And the request header authorization is 'Bearer key-dc-2718' for 2nd ordered request
    And a 3rd ordered GET request to /dc-counted/reno/stock/coffee
    And the request header authorization is 'Bearer key-dc-2718' for 3rd ordered request
    When the request is executed
    And the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | came                 | 1   |
      | of                   | 3   |
      | different[0].pallet  | P-1 |
      | different[0].said    | 40  |
      | different[0].came    | 38  |
      | different[0].damaged | 3   |
    And the response payload properties for 3rd ordered response are:
      | total | 35 |

  Scenario: What somebody types at the dock is how many there are
    Given the floor command is run with 'open dc-typed --empty'
    And the handheld web app with the following properties:
      | url                                               | ${sys:host.url}/dc-typed/reno |
      | device                                            | iPhone 15                     |
      | local storage.appd:dc-typed/reno/handheld:session | key-dc-2718                   |
    And the "/handheld/dock" page is opened
    And the "Number of the pallet" field is filled with "P-1"
    And the "How many are on it" field is filled with '"38"'
    And the "How many of those are damaged" field is filled with '"3"'
    And a GET request to /dc-typed/reno/stock/coffee
    And the request header authorization is 'Bearer key-dc-2718'
    When the "Receive it like that" button is clicked
    And the page shows "The difference is kept with the delivery."
    And the request is executed
    Then the response payload properties are:
      | total | 35 |

  Scenario: A number that was typed and deleted counts as not said
    Given the floor command is run with 'open dc-deleted --empty'
    And the handheld web app with the following properties:
      | url                                                 | ${sys:host.url}/dc-deleted/reno |
      | device                                              | iPhone 15                       |
      | local storage.appd:dc-deleted/reno/handheld:session | key-dc-2718                     |
    And the "/handheld/dock" page is opened
    And the "Number of the pallet" field is filled with "P-1"
    And the "How many are on it" field is filled with '"12"'
    And the "How many are on it" field is filled with '""'
    And a GET request to /dc-deleted/reno/stock/coffee
    And the request header authorization is 'Bearer key-dc-2718'
    When the "Receive it like that" button is clicked
    And the page shows "The difference is kept with the delivery."
    And the request is executed
    Then the response payload properties are:
      | total | 40 |

  Scenario: What is typed for a number and is none is refused at its field, and the pallet waits
    Given the floor command is run with 'open dc-words --empty'
    And the handheld web app with the following properties:
      | url                                               | ${sys:host.url}/dc-words/reno |
      | device                                            | iPhone 15                     |
      | local storage.appd:dc-words/reno/handheld:session | key-dc-2718                   |
    And the "/handheld/dock" page is opened
    And the "Number of the pallet" field is filled with "P-1"
    And the "How many are on it" field is filled with "three"
    And a GET request to /dc-words/reno/deliveries/T-1
    And the request header authorization is 'Bearer key-dc-2718'
    When the "Receive it like that" button is clicked
    And the page shows "Write a whole number in digits only, like 1000"
    And the request is executed
    Then the response payload properties are:
      | came | 0 |

  Scenario: A thousand written with a comma is asked about, and not taken for one
    Given the floor command is run with 'open dc-comma --empty'
    And the handheld web app with the following properties:
      | url                                               | ${sys:host.url}/dc-comma/reno |
      | device                                            | iPhone 15                     |
      | local storage.appd:dc-comma/reno/handheld:session | key-dc-2718                   |
    And the "/handheld/dock" page is opened
    And the "Number of the pallet" field is filled with "P-1"
    And the "How many are on it" field is filled with "1,000"
    And a GET request to /dc-comma/reno/deliveries/T-1
    And the request header authorization is 'Bearer key-dc-2718'
    When the "Receive it like that" button is clicked
    And the page shows "Write a whole number in digits only, like 1000"
    And the request is executed
    Then the response payload properties are:
      | came | 0 |

  Scenario: A delivery that does not say which batch is on a pallet is not taken
    Given the floor command is run with 'open dc-batchless --empty'
    And a POST request to /dc-batchless/reno/deliveries
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | id      | T-2                                          |
      | from    | Alder Trading                                |
      | pallets | [{"pallet":"P-9","sku":"mug","quantity":20}] |
    And the request header authorization is 'Bearer key-planning-2f61'
    When the request is executed
    Then the response status code is 422
    And the response payload properties are:
      | error.message | a pallet has a number, and says what is on it, how many and of which batch |

  Scenario: Somebody whose certificate has run out is never given work that needs it
    Given the floor command is run with 'open dc-lift --empty'
    And a POST request to /dc-lift/reno/pallets/received
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | code | P-1 |
    And the request header authorization is 'Bearer key-dc-2718'
    And the request is executed
    And a 2nd ordered POST request to /dc-lift/reno/work/next
    And the request header authorization is 'Bearer key-dc-2718' for 2nd ordered request
    And a 3rd ordered POST request to /dc-lift/reno/work/next
    And the request header authorization is 'Bearer key-dc-3141' for 3rd ordered request
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | task    | null |
      | waiting | 0    |
    And the response payload properties for 3rd ordered response are:
      | task.kind | put-away |
      | title     | Put away |

  Scenario: A shelf that runs low is filled from the pallet that expires first
    Given the floor command is run with 'open dc-refill --goods coffee'
    And the floor command is run with 'ship dc-refill S-1 coffee=25'
    And the floor command is run with 'work dc-refill devon --times 3'
    And a GET request to /dc-refill/reno/stock/coffee
    And the request header authorization is 'Bearer key-dc-2718'
    When the floor command is run with 'work dc-refill rosa'
    And the request is executed
    Then the floor command's output has the following properties:
      | kind       | refill |
      | about.from | P-1    |
    And the response payload properties are:
      | rows[0].place | A-01 |
      | rows[0].batch | K-11 |
      | rows[0].count | 15   |
