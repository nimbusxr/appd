# demo: [card 1.7s solid]
# demo: [card 3s solid] As it happens
@docs @first-app
Feature: As it happens, as a video
  Maya waits for a book that Ada has. She asks once, and the answer goes on: she hears that it is back, and that somebody else has it now. In
  between, the component that answers her is replaced by a newer one, and her answer goes on with that.

  Scenario: Somebody hears of every change, also of those that a newer version tells
    # demo: [cut]
    Given the library service with the following properties:
      | url | ${sys:host.url}/library/main |
    And the library folder with the following properties:
      | path | ../.data/first-app |
    And the until command with the following properties:
      | command | mise exec -- node ../../acceptance/helper.mjs until |
      | dir     | ../.data/first-app                                  |
      | timeout | 2m                                                  |
    And the loans/component.json file in the library folder is a copy of the demos/first-app/live/loans/component.json file
    And the loans/src/told.rs file in the library folder is a copy of the demos/first-app/live/loans/src/told.rs file
    And the loans/src/lib.rs file in the library folder is a copy of the demos/first-app/live/loans/src/lib.rs file
    And the waiting/page/waiting.js file in the library folder is a copy of the demos/first-app/live/waiting/page/waiting.js file
    And the waiting/page/index.html file in the library folder is a copy of the demos/first-app/live/waiting/page/index.html file
    And the waiting/web.json file in the library folder is a copy of the demos/first-app/live/waiting/web.json file
    And the library.yaml file in the library folder is a copy of the demos/first-app/live/library.yaml file
    And the until command is run with "/_admin/apps/library generation>2 settled=true --steady 2"
    And the until command's exit code is 0
    And a POST request to /loans
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | book | middlemarch |
      | to   | Ada         |
    And a 2nd ordered DELETE request to /loans/middlemarch
    And a 3rd ordered POST request to /loans
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | book | middlemarch |
      | to   | Grace       |
    And the request is executed
    And the response status code is 201
    And the maya web app with the following properties:
      | url          | ${sys:host.url}/library/main |
      | viewport     | 620x560                      |
      | color scheme | light                        |
    And the "/loans/middlemarch" page is opened
    And the page shows "Ada has it"

    # demo: [voice 10.4s] [action] [show browser] A page that updates by itself sounds simple, until you're running it: open connections, people dropping off, and everything they missed in between.
    Then the page shows "Ada has it"

    # demo: [voice 12.6s] [show browser + terminal] Here, Maya's waiting for a book. Ada brings it back, and Maya's page knows right away. The component just answers. appd keeps the line open.
    When the 2nd ordered request is executed
    # demo: [0.2s]
    Then the page shows "It's back"
    # demo: [2.4s]
    And the page shows "It's back. Come and get it."

    # demo: [voice 5.4s] [show editor] [0s] So what happens to that open page when you release a new version? Let's find out.
    When the loans/src/told.rs file in the library folder is a copy of the demos/first-app/live/told.rs file
    Then the loans/src/told.rs file in the library folder contains "weeks"

    # demo: [voice 2.9s] [show source] [0s] This one also says for how many weeks.
    When the until command is run with "/_admin/apps/library settled=true --steady 3"
    # demo: [0.2s]
    Then the until command's exit code is 0

    # demo: [voice 7s] [show browser + terminal] Grace takes the book, and Maya hears it from the new version. On the page she's had open since the start.
    When the 3rd ordered request is executed
    # demo: [0.2s]
    Then the page shows "Grace has it, for 3 weeks"
    # demo: [voice 4.2s] [show browser] Nobody was disconnected, and nothing got lost in between.
    And the page shows "It's back"
