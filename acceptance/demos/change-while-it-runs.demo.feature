# demo: [card 1.7s solid]
# demo: [card 3s solid] Change it while people use it
@docs @library
Feature: Change it while people use it, as a video
  Somebody rates a book in the library and writes a note, while one team releases another look for the covers and a second team puts
  its part into the application and takes it out again. Their page is never loaded again, and what they had begun is still there.

  Scenario: A reader writes a note while two teams release
    # demo: [cut]
    Given the appd command with the following properties:
      | command | appd |
      | dir     | ..   |
      | timeout | 2m   |
    And the library web app with the following properties:
      | url          | ${sys:host.url}/library/main/desk |
      | viewport     | 640x580                           |
      | color scheme | light                             |
    And the library folder with the following properties:
      | path | demos/library |
    And the appd command is run with "apply acceptance/demos/library/library.yaml"
    And the appd command's exit code is 0
    And the "/book/emma" page is opened
    And the page shows "How did you like it?"

    # demo: [voice 8.5s] [action] [show browser] [2.4s] Maya's halfway through a review. Normally, you'd never put out a release right under somebody's hands like this. So let's do it.
    When the "Three stars" button is clicked
    And the "A note for the next reader" field is filled with "Wait for the picnic."

    # demo: [voice 5.7s] [show browser + terminal] Watch the cover. The design team ships a new one while she's still writing.
    And the appd command is run with "replace library main cards 1.1.0"

    # demo: [voice 8.4s] [show browser] [2.4s] And there it is, on the page she already had open. Her stars are still there, and so is every word she wrote.
    Then the "A note for the next reader" field has the value "Wait for the picnic."
    # demo: [6.5s]
    And the page shows "How did you like it?"

    # demo: [voice 8.7s] [show source] That works because this page is put together out of components. appd swaps one, and leaves everything around it alone.
    Then the library.yaml file in the library folder contains "cards: cards@1.0.0"

    # demo: [voice 8.7s] [show browser + terminal] It's not just swapping, either. Another team adds borrowing, a whole new feature, and nobody had to change the page for it.
    When the appd command is run with "install library main circulation@1.0.0"
    And the page shows "Lend it"

    # demo: [voice 6.8s] [show browser + terminal] Changed your mind? One command, and it's gone again, with everything it had plugged into the page.
    And the appd command is run with "remove library main circulation"
    And the page does not show "Lend it"

    # demo: [voice 9.1s] [show browser] [4.6s] That's three changes, live, while she was writing. Nothing restarted, nothing reloaded. Maya just hits send.
    Then the "A note for the next reader" field has the value "Wait for the picnic."
    When the "Send it" button is clicked
    Then the page shows "Thank you"

    # demo: [card 4.3s solid] Change anything. Stop nothing.
