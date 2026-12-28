# demo: [card 1.7s solid]
# demo: [card 4s solid] Two components, and one of them changes
@docs @first-app
Feature: Two components, and one of them changes, as a video
  The library of the first tutorial, written with `appd dev` running. What keeps the loans is changed while it runs, and what it stored stays. A
  second component then has a say in what the first one does, and the first knows nothing about it.

  Scenario: A component is changed while it runs, and another one adds a rule to it
    # demo: [cut]
    Given the library service with the following properties:
      | url | ${sys:host.url}/library/main |
    And the library folder with the following properties:
      | path | ../.data/first-app |
    And the until command with the following properties:
      | command | mise exec -- node ../../acceptance/helper.mjs until |
      | dir     | ../.data/first-app                                  |
      | timeout | 2m                                                  |
    And a POST request to /loans
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | book | middlemarch |
      | to   | Ada         |
    And a 2nd ordered GET request to /loans/middlemarch
    And a 3rd ordered POST request to /holds
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | book | emma |
      | for  | Maya |
    And a 4th ordered POST request to /loans
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | book | emma |
      | to   | Ada  |

    # demo: [voice 10.2s] [action] [show source] Say you want to change one part of an app that people are using right now. Usually that means a new build of everything, a restart, and some luck.
    Then the loans/src/lib.rs file in the library folder contains "// POST /loans"

    # demo: [voice 6.3s] [show api] This component keeps track of loans. It's running, and Ada has just borrowed Middlemarch.
    When the request is executed
    # demo: [6.5s]
    Then the response status code is 201

    # demo: [cut]
    When the loans/src/lib.rs file in the library folder is a copy of the demos/first-app/after/loans/src/lib.rs file
    And the until command is run with "/_admin/apps/library generation=2 settled=true"

    # demo: [voice 7.5s] [action] [show source] So let's change it. From now on, before it lends a book, it asks: does anybody have a rule about that?
    Then the loans/src/lib.rs file in the library folder contains "for rule in entries"

    # demo: [voice 7.4s] [show api] Save the file, and that's it. appd put the new one in place, and Ada's loan is right where it was.
    When the 2nd ordered request is executed
    # demo: [7.6s]
    Then the response payload property to is "Ada" for 2nd ordered response

    # demo: [cut]
    When the holds/Cargo.toml file in the library folder is a copy of the demos/first-app/after/holds/Cargo.toml file
    And the holds/src/lib.rs file in the library folder is a copy of the demos/first-app/after/holds/src/lib.rs file
    And the holds/component.json file in the library folder is a copy of the demos/first-app/after/holds/component.json file
    And the library.yaml file in the library folder is a copy of the demos/first-app/after/library.yaml file
    And the until command is run with "/_admin/apps/library scopes.main.components.holds=holds@1.0.0 settled=true"

    # demo: [voice 6.4s] [action] [show source] Here's the fun part. Somebody else writes a second component, and it brings a rule of its own:
    Then the holds/src/lib.rs file in the library folder contains "ask me before you lend a book"

    # demo: [voice 2.5s] [show api] this book is on hold.
    When the 3rd ordered request is executed
    Then the 3rd ordered response status code is 201

    # demo: [voice 8.6s] [pause 1s] And now Ada can't borrow it. Two components, one rule, and the first one never had to hear about the second.
    When the 4th ordered request is executed
    Then the response payload property error.message is "kept for Maya" for 4th ordered response
