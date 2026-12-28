# demo: [card 1.7s solid]
# demo: [card 3s solid] What the phone can do
@docs @library @device
Feature: What the phone can do, as a video
  Somebody hands a book back at the desk. Their phone asks whether they agree, signs that, and shows it as a code. The desk's device reads the code
  and shows a receipt, which the phone reads with its camera. Neither of the two has a connection.

  Scenario: A phone signs what somebody agreed to, and its camera reads the receipt
    # demo: [cut]
    Given the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 3m                |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the scene command is run with "two-devices.mjs port-library --library"
    And the scene command's exit code is 0
    And the handback folder with the following properties:
      | path | ../examples/library/components/handback |
    And the phone service with the following properties:
      | url | http://127.0.0.1:8797 |
    And the reader ios app with the following properties:
      | app         | ../examples/library/ios/build/Library.app |
      | device      | iPhone 17                                 |
      | permissions | camera                                    |
    And the reader app is opened with the "appd-library://open?at=${sys:host.url}/port-library/main/desk/book/persuasion&edge=8797" link
    And the reader app shows "Due back on"
    And a POST request to /_edge/nodes/port-library-127-0-0-1-8787/sync on phone
    And the request is executed on phone
    And a 2nd ordered POST request to /_edge/nodes/port-library-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for 2nd ordered request on phone
    And the request payload properties for 2nd ordered request on phone are:
      | up | false |
    And the 2nd ordered request is executed on phone
    And a 3rd ordered POST request to /_edge/nodes/port-library-127-0-0-1-8787/link on phone
    And a request payload using an application/json empty content template for 3rd ordered request on phone
    And the request payload properties for 3rd ordered request on phone are:
      | up | false |

    # demo: [voice 8.4s] [action] [show phone] [whole] No signal at all, and Ada wants to give her book back. So how does the desk know it's really her, and that she really agreed?
    When the "Hand it back at the desk" button is tapped in the reader app
    Then the reader app shows "Hand back Persuasion at the main library"

    # demo: [voice 4.8s] Her phone asks her, and then signs exactly what she said yes to.
    When the "I agree" button is tapped in the reader app
    Then within 20s the reader app shows "For the other device to read"

    # demo: [voice 5.4s] [1s] That's this code. The desk can check it on the spot, without asking anybody.
    When the "Hold this up to the device at the desk. It is good for ten minutes." element is scrolled into view in the reader app
    # demo: [4.6s]
    Then the reader app shows "Hold this up to the device at the desk. It is good for ten minutes."

    # demo: [cut]
    When the helper command is run with "serve http://127.0.0.1:8790/@port-library-desk/port-library/main --to card-desk --picture acceptance/compositions/port-library.png"
    Then the helper command's exit code is 0
    When the reader app's camera sees compositions/port-library.png
    And the reader app is opened with the "appd-library://open?at=${sys:host.url}/port-library/main/desk/book/persuasion&edge=8797" link
    And the reader app shows "Due back on"
    And the 3rd ordered request is executed on phone
    And the "Hand it back at the desk" button is tapped in the reader app
    And the "I agree" button is tapped in the reader app
    And the "Hold this up to the device at the desk. It is good for ten minutes." element is scrolled into view in the reader app

    # demo: [voice 6.4s] [action] [show phone] And it works the other way round. The desk signs a receipt, and her phone reads it with its camera.
    When the "Then read their receipt" button is tapped in the reader app
    Then the reader app shows "Persuasion is back. Thank you."

    # demo: [voice 8.7s] [show source] For the team, signing is one more word on the button. appd takes care of the keys, and tells the library once there's a connection.
    And the src/lib.rs file in the handback folder contains '.sign(sign(agrees, "code")'
