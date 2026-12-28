# demo: [card 1.7s solid]
# demo: [card 3s solid] Some people first
@docs @library
Feature: Some people first, as a video
  Two readers have the same book open, one in a browser and one on an iPhone. A new version of one part goes to a fifth of all readers. One
  of the two is among them. Who that is goes by the reader's own number, so it is the same one each time. Then it goes to everybody.

  Scenario: A new version goes to a fifth of the readers, and then to all
    # demo: [cut]
    Given the appd command with the following properties:
      | command | appd |
      | dir     | ..   |
      | timeout | 2m   |
    And the appd command is run with "apply examples/library/compositions/library.yaml --as city-library"
    And the library web app with the following properties:
      | url                                               | ${sys:host.url}/city-library/main/desk |
      | viewport                                          | 520x580                                |
      | color scheme                                      | light                                  |
      | local storage.appd:city-library/main/desk:session | card-maya                              |
    And the reader ios app with the following properties:
      | app    | ../examples/library/ios/build/Library.app |
      | device | iPhone 17                                 |
    And the "/book/emma" page is opened
    And the page shows "Lend it"
    And the reader app is opened with the "appd-library://open?at=${sys:host.url}/city-library/main/desk/book/emma&session=card-ada-4" link
    And the reader app shows "Lend it"

    # demo: [voice 9.2s] [action] [show browser + phone] Every release is a bit of a gamble. So you'd like a few people to get it first, and that usually means feature flags all over your code.
    Then the page shows "Lend it"
    And the reader app shows "Lend it"

    # demo: [voice 7.9s] [show terminal] There's no flag in this code. The team just tells appd: this new version, for one reader in five.
    When the appd command is run with "variant city-library main circulation next circulation@1.1.0 --percent 20"

    # demo: [voice 8.8s] [show browser + phone] [pause 1s] Ada's one of them, so her phone has the new button. Maya isn't. appd picks who's in, and keeps them there.
    Then the reader app shows "Lend it for three weeks, 3 on the shelf"
    And the page does not show "For three weeks"

    # demo: [voice 7.8s] And they're both on the same library, with the same books and the same loans. Nothing had to be copied for this.
    And the page shows "Lend it"

    # demo: [voice 3.3s] [show terminal] Looks good? Then everybody gets it.
    When the appd command is run with "promote city-library main circulation next"

    # demo: [voice 6s] [show browser + phone] [pause 1s] Maya didn't reload, Ada didn't update, and there's no old flag to clean up.
    Then the page shows "For three weeks"
    And the reader app shows "Lend it for three weeks, 3 on the shelf"
