# demo: [card 1.7s solid]
# demo: [card 3s solid] A look of its own
@docs @library
Feature: A look of its own, as a video
  The library gets other colors and letters from its composition, and no component is built for it. The covers are drawn by a component of the
  design team, which is replaced by itself. A browser and a phone show both a moment later.

  Scenario: The library gets other colors and letters, and then other covers
    # demo: [cut]
    Given the look folder with the following properties:
      | path | ../.data/look |
    And the library.yaml file in the look folder is a copy of the ../examples/library/compositions/library.yaml file
    And the appd command with the following properties:
      | command | appd          |
      | dir     | ../.data/look |
      | timeout | 2m            |
    And the appd command is run with "apply --as hill-library"
    And the appd command's exit code is 0
    And the library web app with the following properties:
      | url          | ${sys:host.url}/hill-library/main/desk |
      | viewport     | 520x580                                |
      | color scheme | light                                  |
    And the reader ios app with the following properties:
      | app    | ../examples/library/ios/build/Library.app |
      | device | iPhone 17                                 |
    And the "/home" page is opened
    And the reader app is opened with the "appd-library://open?at=${sys:host.url}/hill-library/main/desk/home" link

    # demo: [voice 7.9s] [action] [show browser + phone] Changing how an app looks usually means touching every screen, on every platform, and shipping all of it again.
    Then the page shows "Library"
    And the reader app shows "Library"

    # demo: [cut]
    When the library.yaml file in the look folder has the content:
      """
      application: hill-library
      components:
        desk:
          artifact: shell@1.0.0
          web: library-web@1.0.0
          config:
            brand: Library
            home: home
            shown: handed

            theme:
              accent: "#b4532a"
              paper: "#fbf4e8"
              soft: "#8a6d5c"
              line: "#e6d9c5"
              textStyle:
                headline: { fontFamily: serif }
                title: { fontFamily: serif }
                largeTitle: { fontFamily: serif }

        cards: cards@1.0.0
        books: books@1.0.0
        loans: loans@1.0.0
        circulation: circulation@1.0.0
        readers: readers@1.0.0
        handback: handback@1.0.0
      """

    # demo: [voice 6s] [action] [show source] In appd, the colors and the letters are a few lines in the application's own file.
    Then the library.yaml file in the look folder contains 'accent: "#b4532a"'

    # demo: [voice 2.6s] [show terminal] Change them, apply the file,
    When the appd command is run with "apply"

    # demo: [voice 5.3s] [show browser + phone] and every open screen follows. No component was built again.
    Then the page shows "Library"
    And the reader app shows "Library"

    # demo: [voice 5.5s] [show terminal] And if you want more than colors, whoever draws the covers can release a new one, too.
    When the appd command is run with "replace hill-library main cards 1.1.0"

    # demo: [voice 5.2s] [show browser + phone] It shows up everywhere a book does, and no other team had to do a thing.
    Then the page shows "Library"
    And the reader app shows "Library"
