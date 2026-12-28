# demo: [card 1.7s solid]
# demo: [card 3s solid] Without a connection
@docs @library
Feature: Without a connection, as a video
  A reader's phone has no connection. They keep a book a week longer all the same: the parts of the library that this takes run on the
  phone. When it is connected again the library has it, once.

  Scenario: A book is kept a week longer on a phone that has no connection
    # demo: [cut]
    Given the appd command with the following properties:
      | command | appd |
      | dir     | ..   |
      | timeout | 2m   |
    And the loans folder with the following properties:
      | path | ../examples/library/components/loans |
    And the appd command is run with "apply examples/library/compositions/library.yaml --as river-library"
    And the library web app with the following properties:
      | url          | ${sys:host.url}/river-library/main/desk |
      | viewport     | 520x580                                 |
      | color scheme | light                                   |
    And the reader ios app with the following properties:
      | app    | ../examples/library/ios/build/Library.app |
      | device | iPhone 17                                 |
    And the phone service with the following properties:
      | url | http://127.0.0.1:8797 |
    And a POST request to /_edge/nodes/river-library-127-0-0-1-8787/sync on phone
    And a 2nd ordered POST request to /_edge/nodes/river-library-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for 2nd ordered request on phone
    And the request payload properties for 2nd ordered request on phone are:
      | up | false |
    And a 3rd ordered POST request to /_edge/nodes/river-library-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for 3rd ordered request on phone
    And the request payload properties for 3rd ordered request on phone are:
      | up | true |
    And the "/book/persuasion" page is opened
    And the page shows "96 pages left, about 20 a day"
    And the reader app is opened with the "appd-library://open?at=${sys:host.url}/river-library/main/desk/book/persuasion&edge=8797" link
    And the reader app shows "96 pages left, about 20 a day"
    And the request is executed on phone

    # demo: [voice 11.6s] [action] [show browser + phone] Making an app work offline is one of those jobs that never ends. You store things on the phone, you write the logic a second time, and then you have to bring it all together again.
    Then the page shows "96 pages left, about 20 a day"
    And the reader app shows "96 pages left, about 20 a day"

    # demo: [voice 7.9s] [show source] Here's what the library's team wrote instead. This line says: this component may live on a phone.
    And the component.json file in the loans folder contains '"embed": true'

    # demo: [voice 3s] [show browser + phone] So when Ada's train goes into a tunnel,
    When the 2nd ordered request is executed on phone
    And the reader app shows "No connection. What you press is kept here, and sent later."

    # demo: [voice 4.6s] the very same component keeps running, right on her phone.
    And the "Keep longer" button is tapped in the reader app

    # demo: [voice 4.9s] She keeps her book a week longer, and gets an answer immediately.
    Then the reader app shows "96 pages left, about 8 a day"
    And the page shows "96 pages left, about 20 a day"

    # demo: [voice 6.8s] [2s] Out of the tunnel, appd sends what she did, and the library checks it as if she'd done it there.
    When the 3rd ordered request is executed on phone
    Then the page shows "96 pages left, about 8 a day"

    # demo: [voice 7.7s] And even if it's sent twice, it counts once. That's the part you really don't want to write yourself.
    And the reader app shows "96 pages left, about 8 a day"
