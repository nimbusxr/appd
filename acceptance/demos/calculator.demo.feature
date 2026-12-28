# demo: [card 1.7s solid]
# demo: [card 3.4s solid] Offline, and still up to date
@docs @calculator
Feature: Offline, and still up to date, as a video
  A calculator for the iPhone. It fetches its component when it is opened for the first time, and works with no connection from then on. Its
  team releases another version, with a row of keys more, and the calculator that is open gets it, with no new app. A phone asks for that
  about once a minute. Here it is told to ask at once, so that nobody has to wait for it.

  Scenario: A calculator that was opened once works without a connection, and gets a row of keys while it is open
    # demo: [cut]
    Given the calculator ios app with the following properties:
      | app    | ../examples/calculator/ios/build/Calculator.app |
      | device | iPhone 17                                       |
    And the appd command with the following properties:
      | command | appd |
      | dir     | ..   |
      | timeout | 2m   |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
    And the phone service with the following properties:
      | url | http://127.0.0.1:8797 |
    And a POST request to /_edge/nodes/calculator/link on phone
    And a request payload using an application/json empty content template for request on phone
    And the request payload properties for request on phone are:
      | up | false |
    And a 2nd ordered POST request to /_edge/nodes/calculator/link on phone
    And a 3rd ordered POST request to /_edge/nodes/calculator/link on phone
    And a request payload using an application/json empty content template for 3rd ordered request on phone
    And the request payload properties for 3rd ordered request on phone are:
      | up | false |
    And a 4th ordered POST request to /_edge/nodes/calculator/link on phone
    And a 5th ordered POST request to /_edge/nodes/calculator/link on phone
    And a request payload using an application/json empty content template for 5th ordered request on phone
    And the request payload properties for 5th ordered request on phone are:
      | up | false |
    And a 6th ordered POST request to /_edge/nodes/calculator/sync on phone
    And the calculator app is launched
    And the calculator app shows "Getting your calculator"
    And the request is executed on phone
    And the appd command is run with "apply examples/calculator/compositions/calculator.yaml"

    # demo: [voice 9.2s] [action] [show phone] [whole] An app that works offline is nice, until you want to change it. Then it's a new build, a review, and waiting for everybody to update.
    When the 2nd ordered request is executed on phone
    And the "1" button is tapped in the calculator app
    And the "divided by" button is tapped in the calculator app
    And the "3" button is tapped in the calculator app

    # demo: [cut]
    And the 3rd ordered request is executed on phone
    And the helper command is run with "signal dev.appd.calculator off"
    And the helper command's exit code is 0

    # demo: [voice 11.7s] [action] This calculator got its logic from appd when it was first opened. Since then, it runs right on the phone. No signal, no problem, and nothing you type is sent anywhere.
    And the "times" button is tapped in the calculator app
    And the "3" button is tapped in the calculator app
    # demo: [pause 9s]
    And the "equals" button is tapped in the calculator app

    # demo: [cut]
    And the helper command is run with "signal dev.appd.calculator on"
    And the helper command's exit code is 0
    And the 4th ordered request is executed on phone
    And the "clear" button is shown in the calculator app

    # demo: [voice 10.2s] [action] [show phone + terminal] Now it's back online, and the team wants to add a row of keys. Releasing it is one command. No new app, and nobody has to update anything.
    And the appd command is run with "replace calculator phone keys 1.1.0"

    # demo: [cut]
    And the 6th ordered request is executed on phone

    # demo: [voice 5.7s] [action] [show phone] A moment or so later, there they are, on a calculator that was open the whole time.
    Then the calculator app shows "squared"

    # demo: [voice 2.4s] [pause 1.5s] Its history is still there, too.
    When the "History" button is tapped in the calculator app
    And the calculator app shows "1 divided by 3 times 3 equals 1"

    # demo: [cut]
    And the "Done" button is tapped in the calculator app
    And the 5th ordered request is executed on phone
    And the helper command is run with "signal dev.appd.calculator off"
    And the helper command's exit code is 0

    # demo: [voice 7.6s] [action] [pause 1s] And the new keys work offline as well. So it works wherever you are, and you can still change it any time.
    And the "clear" button is tapped in the calculator app
    And the "5" button is tapped in the calculator app
    And the "squared" button is tapped in the calculator app
    And the "equals" button is tapped in the calculator app
    Then the calculator app shows '"25"'
