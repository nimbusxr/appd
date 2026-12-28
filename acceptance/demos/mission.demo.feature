# demo: [card 1.7s solid]
# demo: [card 4.1s solid] What a team tries, and what it does to people
@docs @mission
Feature: Mission control, as a video
  Mission control is an application that watches another one. A team offers half of its customers a slower and free delivery, and its page says what
  that does for them. Then people are in a hurry, too many of them leave, and the trial ends by itself at the limit that was agreed.

  Scenario: A trial that costs too many customers ends by itself
    # demo: [cut]
    Given the mission command with the following properties:
      | command | mise exec -- node mission.mjs |
      | dir     | scenes                        |
      | timeout | 4m                            |
    And the appd command with the following properties:
      | command | appd |
      | dir     | ..   |
      | timeout | 1m   |
    And the mission command is run with "open control --trial 50"
    And the mission command's exit code is 0
    And the mission command is run with "shop control --people 60"
    And the mission command's exit code is 0
    And the control web app with the following properties:
      | url                                            | ${sys:host.url}/control/main |
      | viewport                                       | 1180x730                     |
      | color scheme                                   | dark                         |
      | local storage.appd:control/main/office:session | key-mission-2002             |
    And the shop web app with the following properties:
      | url                                                    | ${sys:host.url}/control-shop/ecommerce |
      | viewport                                               | 1180x620                               |
      | color scheme                                           | light                                  |
      | local storage.appd:control-shop/ecommerce/shop:session | key-ada-5d0c81f3                       |
    And the "/shop/product/mug" page of the shop web app is opened
    And the "Add Matte Stoneware Mug to bag" button is clicked
    And the "Bag (1)" link is clicked
    And the page shows "Your bag"
    And the "/office/product" page of the control web app is opened
    And the page shows "Finish their order"
    And within 20s the page title is "Product · Mission control"

    # demo: [voice 8.5s] [action] [show browser] [8.7s] You try something new on half of your customers. And then somebody has to remember to look at the numbers, and pull it if it goes wrong.
    Then the page shows "Finish their order"

    # demo: [cut]
    When the "/shop/checkout" page of the shop web app is opened
    Then the page shows "No-rush delivery, within a week"

    # demo: [voice 11.1s] [action] [show browser] [0.8s] Here the shop offers a slower delivery for free. Half of the people see it. appd splits them, and counts each side, so nobody had to build that.
    Then the page shows "No-rush delivery, within a week"
    # demo: [10.5s]
    When the pointer is moved over "No-rush delivery, within a week"

    # demo: [cut]
    When the "/office/product/trial/no-rush-first" page of the control web app is opened
    Then the page shows "End it now"
    And within 20s the page title is "No-rush delivery first · Mission control"

    # demo: [voice 3.7s] [action] [show browser] [0.8s] The team agreed up front how bad it may get.
    When the pointer is moved over "For customers"
    # demo: [2.2s]
    Then the page shows "End it now"

    # demo: [voice 4.9s] [1.4s] Once it's clear that fewer than half of them still order, it's over.
    When the page is scrolled to the bottom
    # demo: [2.6s]
    Then the page shows "It ends by itself once it is sure that fewer than 50 of 100 customers get there."

    # demo: [voice 5.3s] [show terminal] And then it goes wrong. People are in a hurry, and they leave.
    When the mission command is run with "shop control --hurry 100"
    # demo: [2.5s]
    Then the mission command's exit code is 0

    # demo: [cut]
    When the mission command is run with "decided control Ended"
    Then the mission command's exit code is 0
    And within 20s the page shows "Past its limit"

    # demo: [voice 8.9s] [action] [show browser] Nobody was watching, and it didn't matter. Mission control ended the trial, and everybody has the old delivery again.
    And the page shows "Past its limit"
    When the pointer is moved over "Too few customers got there, so it ended itself"
    Then the page shows "Past its limit"

    # demo: [voice 7.1s] [show terminal] And by the way: that's one application steering another, with only the permissions that it was given.
    When the appd command is run with "steerers control-shop"
    Then the appd command's exit code is 0
