# demo: [card 1.7s solid]
# demo: [card 3.1s solid] One page, five apps
@docs @five-apps
Feature: One page in five apps, as a video
  A page of the library in a browser, and in four apps for phones: with SwiftUI and with React Native on an iPhone, with Compose and with Flutter on
  Android. What is on it one component says, and a new version of that is in all five a moment later.

  Scenario: A new look for the covers is in five apps at once
    # demo: [cut]
    Given the appd command with the following properties:
      | command | appd |
      | dir     | ..   |
      | timeout | 2m   |
    And the app folder with the following properties:
      | path | ../examples/library/react-native |
    And the appd command is run with "apply examples/library/compositions/library.yaml --as five-apps"
    And the appd command's exit code is 0
    And the library web app with the following properties:
      | url          | ${sys:host.url}/five-apps/main/desk |
      | viewport     | 640x580                             |
      | color scheme | light                               |
    And the "/book/villette" page is opened
    And the page shows "How did you like it?"
    And the swift ios app with the following properties:
      | app    | ../examples/library/ios/build/Library.app |
      | device | iPhone 17                                 |
    And the swift app is opened with the "appd-library://open?at=${sys:host.url}/five-apps/main/desk/book/villette" link
    And the swift app shows "Villette"
    And the compose android app with the following properties:
      | apk        | test-android/build/outputs/apk/debug/starter-debug.apk |
      | device     | appd-phone                                             |
      | host ports | 8787                                                   |
    And the compose app is opened with the "appd-starter://open?at=http://localhost:8787/five-apps/main/desk/book/villette" link
    And the compose app shows "Villette"
    And the flutter android app with the following properties:
      | apk        | test-flutter/build/app/outputs/flutter-apk/app-debug.apk |
      | device     | appd-phone                                               |
      | host ports | 8787                                                     |
    And the flutter app is opened with the "appd-flutter://open?at=http://localhost:8787/five-apps/main/desk/book/villette" link
    And the flutter app shows "Villette"
    And the react ios app with the following properties:
      | app    | ../examples/library/react-native/ios/build/app/Build/Products/Release-iphonesimulator/Library.app |
      | device | iPhone 17                                                                                         |
    And the react app is opened with the "appd-library://open?at=${sys:host.url}/five-apps/main/desk/book/villette" link
    And the react app shows "Villette"

    # demo: [voice 4.3s] [action] [show browser] [whole] Five apps, in five different technologies: the web,
    Then the page shows "Villette"

    # demo: [voice 8.4s] [show phone] SwiftUI, Compose, Flutter, and React Native. Normally, somebody builds this page five times.
    And the swift app shows "Villette"
    And the compose app shows "Villette"
    And the flutter app shows "Villette"
    And the react app shows "Villette"

    # demo: [voice 9.1s] [show editor] So here's one of them. All of it. And there isn't a word in it about books, because the page comes from the components, while it runs.
    And the index.js file in the app folder contains "AppdScreens"

    # demo: [voice 3.4s] [show terminal] Which means that a change happens in one place.
    When the appd command is run with "replace five-apps main cards 1.1.0"

    # demo: [voice 3.6s] [show phone] One command, and all five have the new cover.
    Then the swift app shows "Villette"
    And the compose app shows "Villette"
    And the flutter app shows "Villette"
    And the react app shows "Villette"

    # demo: [voice 4.1s] [show browser] Nobody built an app again. Nobody had to update one.
    And the page shows "Villette"
