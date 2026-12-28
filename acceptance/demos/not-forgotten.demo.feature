# demo: [card 1.7s solid]
# demo: [card 3s solid] It is not forgotten
@docs @first-app
Feature: What follows is not forgotten, as a video
  A book is due, and its reader is to have a letter. Nobody asks for that: it follows from the loan. What writes the letters is not there yet, so it
  fails, and is tried again and again. Then a component for letters is added, and the next try succeeds.

  Scenario: What has to follow a change is tried until it succeeds
    # demo: [cut]
    Given the library service with the following properties:
      | url | ${sys:host.url}/library/main |
    And the library folder with the following properties:
      | path | ../.data/first-app |
    And the until command with the following properties:
      | command | mise exec -- node ../../acceptance/helper.mjs until |
      | dir     | ../.data/first-app                                  |
      | timeout | 2m                                                  |
    And the loans/src/lib.rs file in the library folder is a copy of the demos/first-app/follows/loans/src/lib.rs file
    And the slip/page/slip.js file in the library folder is a copy of the demos/first-app/follows/slip/page/slip.js file
    And the slip/page/index.html file in the library folder is a copy of the demos/first-app/follows/slip/page/index.html file
    And the slip/web.json file in the library folder is a copy of the demos/first-app/follows/slip/web.json file
    And the library.yaml file in the library folder is a copy of the demos/first-app/follows/library.first.yaml file
    And the until command is run with "/_admin/apps/library generation>1 settled=true --steady 2"
    And the until command's exit code is 0
    And a POST request to /loans
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | book | Emma |
      | to   | Maya |
    And a 2nd ordered GET request to /letters/Maya
    And the slip web app with the following properties:
      | url          | ${sys:host.url}/library/main |
      | viewport     | 640x580                      |
      | color scheme | light                        |

    # demo: [voice 11.1s] [action] [show source] "Send a reminder when the loan is over." Sounds easy. Then you need a scheduler, a queue, retries, and something that notices when all of that breaks.
    When the loans/component.json file in the library folder is a copy of the demos/first-app/follows/loans/component.json file
    # demo: [voice 5.6s] [5.8s] [show source] In appd it's this. After a loan changes, run Remind.
    Then the loans/component.json file in the library folder contains '"after": "Remind"'

    # demo: [cut]
    When the until command is run with "/_admin/apps/library settled=true --steady 3"
    Then the until command's exit code is 0
    When the "/loans/Emma" page is opened
    Then the page shows "On the shelf"
    And within 5s the page title is "Your library"

    # demo: [voice 8.1s] [action] [show browser + terminal] To keep this short, a loan lasts five seconds here. And we've made it hard on purpose: nothing in this app can send a letter yet.
    When the request is executed
    # demo: [0.2s]
    Then the page shows "Maya has it"
    And the page does not show "try 1"

    # demo: [voice 3.7s] [show browser] So it fails. And appd doesn't drop it.
    And within 20s the page shows "try 1"

    # demo: [voice 4.4s] It tries again after two seconds, then four, then eight.
    And within 40s the page shows "try 3"

    # demo: [voice 5.1s] [show source] [0s] Now somebody adds the component that writes letters, while all of this is running.
    When the letters/src/lib.rs file in the library folder is a copy of the demos/first-app/follows/letters/src/lib.rs file
    # demo: [5.3s]
    Then the letters/src/lib.rs file in the library folder contains "Please bring back"

    # demo: [cut]
    When the letters/Cargo.toml file in the library folder is a copy of the demos/first-app/follows/letters/Cargo.toml file
    And the letters/component.json file in the library folder is a copy of the demos/first-app/follows/letters/component.json file
    And the library.yaml file in the library folder is a copy of the demos/first-app/follows/library.yaml file
    And the until command is run with "/_admin/apps/library settled=true --steady 1"
    Then the until command's exit code is 0

    # demo: [voice 2.6s] [action] [show browser] [1.2s] And the next try just works.
    And within 90s the page shows "is written"
    And the page shows "The letter to Maya is written"

    # demo: [voice 4.1s] [show browser + terminal] Nobody had to dig out what was missed, because nothing was.
    When the 2nd ordered request is executed
    Then the response payload property says is "Please bring back Emma." for 2nd ordered response
