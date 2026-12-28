# demo: [card 1.7s solid]
# demo: [card 3.2s solid] One part, on every screen
@docs @library
Feature: One part, on every screen, as a video
  How a book looks in the library is one component. A browser draws what it says, and so does an iPhone, with views of its own. A new version
  of it is on both a moment later, and the app on the phone is the one that was there before.

  Scenario: The covers get another look in a browser and on a phone at once
    # demo: [cut]
    Given the appd command with the following properties:
      | command | appd |
      | dir     | ..   |
      | timeout | 2m   |
    And the cards folder with the following properties:
      | path | ../examples/library/components/cards |
    And the appd command is run with "apply examples/library/compositions/library.yaml --as town-library"
    And the library web app with the following properties:
      | url          | ${sys:host.url}/town-library/main/desk |
      | viewport     | 520x580                                |
      | color scheme | light                                  |
    And the reader ios app with the following properties:
      | app    | ../examples/library/ios/build/Library.app |
      | device | iPhone 17                                 |
    And the "/book/villette" page is opened
    And the page shows "How did you like it?"
    And the reader app is opened with the "appd-library://open?at=${sys:host.url}/town-library/main/desk/book/villette" link
    And the reader app shows "How did you like it?"

    # demo: [voice 7.7s] [action] [show browser + phone] Usually you'd build this page twice. Once for the web, once for the phone, and then you'd keep the two in step forever.
    Then the page shows "How did you like it?"
    And the reader app shows "How did you like it?"

    # demo: [voice 8.9s] [show source] Here, one component says what's on it: a sky, a hill, a title. It has no idea what it'll be drawn on.
    And the src/hill.rs file in the cards folder contains "path(HILL"

    # demo: [voice 10.3s] [show browser + phone] appd's SDKs take it from there. In the browser it's a web page, and on the phone those are real native views, not a web page in a box.
    And the page shows "Villette"

    # demo: [voice 6.6s] [show terminal] And that pays off when something changes. The design team puts out a new cover, once.
    When the appd command is run with "replace town-library main cards 1.1.0"

    # demo: [voice 7.3s] [show browser + phone] [pause 2s] Both have it, right away. No reload, no app store, and nobody had to build the app again.
    Then the page shows "Villette"
    And the reader app shows "Villette"
