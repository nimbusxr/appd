# demo: [card 1.7s solid]
# demo: [card 3.7s solid] A building that goes on by itself
@docs @distribution
Feature: A building that goes on by itself, as a video
  A distribution center loses its line to the cloud while people work. A machine in the building decides who does what, so nobody is given what
  somebody else has. When the line is back, the cloud is told all of it.

  Scenario: The line of a building is cut while somebody picks an order
    # demo: [cut]
    Given the floor command with the following properties:
      | command | mise exec -- node floor.mjs |
      | dir     | scenes                      |
      | timeout | 3m                          |
    And the floor command is run with "open center --building --handhelds devon,rosa"
    And the floor command's exit code is 0
    And the floor command is run with "ship center S-1 coffee=5"
    And the floor command's exit code is 0
    And the devon web app with the following properties:
      | url                                             | ${sys:edge.url}/@center-devon/center/reno |
      | viewport                                        | 500x560                                   |
      | color scheme                                    | light                                     |
      | local storage.appd:center/reno/handheld:session | key-dc-2718                               |
    And the office web app with the following properties:
      | url                                           | ${sys:host.url}/center/reno |
      | viewport                                      | 900x620                     |
      | color scheme                                  | light                       |
      | local storage.appd:center/reno/office:session | key-dc-5772                 |
    And the "/office/shipment/S-1" page of the office web app is opened
    And the page shows "Ground Coffee"
    And the "/handheld" page of the devon web app is opened
    And within 20s the page title is "Work · Distribution"
    And the pointer is moved over "1 waiting"

    # demo: [voice 8.2s] [8.4s] [action] [show browser] A warehouse can't stop because the internet did. But most software lives in the cloud, so usually it does stop.
    Then the page shows "Give me the next"

    # demo: [cut]
    When the floor command is run with "signal center building devon rosa --off"
    Then the floor command's exit code is 0

    # demo: [voice 9.5s] [action] [show browser] Here the line has just been cut, and Devon keeps picking. The components that run this job are on the handheld, and on a machine in the building.
    When the "Give me the next" button is clicked
    Then the page shows "Scan A-01"
    When the pointer is moved over "Scan A-01"

    # demo: [voice 5.8s] They're the same components that run in the cloud. Nobody wrote an offline version of them.
    When the "Scan A-01" button is clicked
    And the "Code" field is filled with "A-01"
    And the "Use code" button is clicked
    Then the page shows "Scan batch K-11"
    When the "Scan batch K-11" button is clicked
    And the "Code" field is filled with "K-11"
    And the "Use code" button is clicked
    # demo: [1.0s]
    Then the page does not show "Scan batch K-11"

    # demo: [cut]
    When the "/office/shipment/S-1" page of the office web app is opened
    Then within 20s the page title is "S-1 · Distribution"
    When the pointer is moved over "Send it with what there is"
    Then the page shows "asked"

    # demo: [voice 3s] [action] [show browser] [4.2s] The office hasn't heard about any of it yet.
    And the page shows "asked"

    # demo: [voice 9.3s] [show browser] [1s] And when the line comes back, appd brings the two together by itself. Every scan arrives, and each one counts once.
    When the floor command is run with "signal center building devon rosa --on"
    Then the page shows "picked"
