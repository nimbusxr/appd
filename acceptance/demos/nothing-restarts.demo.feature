# demo: [card 1.7s solid]
# demo: [card 3.1s solid] Nothing has to restart
@docs @main-street
Feature: Nothing has to restart, as a video
  A library lends a book every second. appd says what it is made of, as a file, and in that file a key has only a name. Then the library gets a new key,
  which is mistyped at first, and another printer. Nothing is started again for any of it, and nobody's loan fails.

  Scenario: A library gets another key and another printer while people borrow books, and not one loan fails
    # demo: [cut]
    Given the appd command with the following properties:
      | command | appd |
      | dir     | ..   |
      | timeout | 2m   |
    # Whoever edits the file here has written it already, and their editor only puts it there.
    And the editing command with the following properties:
      | command    | appd                                                |
      | dir        | ..                                                  |
      | env.EDITOR | cp acceptance/demos/main-street/editor/library.yaml |
      | timeout    | 2m                                                  |
    And the running folder with the following properties:
      | path | demos/main-street/running |
    And the editor folder with the following properties:
      | path | demos/main-street/editor |
    And the around service with the following properties:
      | url | http://127.0.0.1:9001 |
    And the library web app with the following properties:
      | url          | http://127.0.0.1:9000 |
      | viewport     | 640x580               |
      | color scheme | light                 |
    And a POST request to /open on around
    And a 2nd ordered GET request to /loans on around
    And the appd command is run with "secret city/our-key key-1843"
    And the appd command is run with "apply acceptance/demos/main-street/running/library.yaml"
    And the appd command's exit code is 0
    And the "/" page is opened
    And the request is executed on around
    And within 60s the page shows "6 loans"

    # demo: [voice 8.7s] [action] [show browser] Say you run a library. Somebody borrows a book about every second, and this page shows each one as it happens.
    Then within 60s the page shows "15 loans"

    # demo: [voice 9.5s] Two other systems are part of every loan. The city's register checks who's borrowing, and a printer at the front desk prints the slip.
    And within 60s the page shows "25 loans"

    # demo: [voice 6.1s] [show browser + terminal] The library runs on appd. So let's ask appd what it's running.
    When the appd command is run with "get library"
    Then the appd command's exit code is 0

    # demo: [voice 11.2s] [show source] What we get is a file, and that's the whole library. There's one part in it, called loans. That's the code we wrote, the one that lends the books.
    And the library.yaml file in the running folder contains "loans@1.0.0"

    # demo: [voice 6.3s] [show source] Below that are the two systems it talks to. Here's the printer, with its address.
    And the library.yaml file in the running folder contains "http://front-desk.localhost:9000"

    # demo: [voice 12.9s] [show source] And here's the register. It only answers if we send it a key. But look, the key isn't in the file. There's only a name for it, city/our-key.
    And the library.yaml file in the running folder contains "city/our-key"

    # demo: [voice 12.7s] [show browser] The key itself, we gave to appd earlier, under that name. So for every loan, appd looks up the name, and sends the key. That's the gray one you see on each loan.
    And within 60s the page shows "41 loans"

    # demo: [voice 12s] Now the city sends us a new key. Usually, changing that means a restart, so somebody does it at night. We'll do it right now, with people standing in line.
    And within 60s the page shows "53 loans"

    # demo: [voice 5.1s] Just keep an eye on the green number up there. That's how many loans failed.
    And within 60s the page shows "59 loans"

    # demo: [voice 7s] [show browser + terminal] So, same name, new key. And, oops. We mistyped it.
    When the appd command is run with "secret city/our-key kye-2071"
    Then the appd command's exit code is 0

    # demo: [voice 11.6s] [show browser] The city says no to that one. You can see it on every loan now. But the loans still go through, because appd kept the old key, and tries that one next.
    And within 60s the page shows "73 loans"

    # demo: [voice 4.3s] [show browser + terminal] So nobody in line notices a thing, and we can just fix it.
    When the appd command is run with "secret city/our-key key-2071"
    Then the appd command's exit code is 0

    # demo: [voice 10s] [show browser] And there it is, in blue. The very next loan has the new key. And we never touched the file, because the name in it is still the same.
    And within 60s the page shows "86 loans"

    # demo: [voice 11.6s] Next, the printer breaks. Luckily, there's another one upstairs. Where the printer is, that's in the file. So this time, we do change the file.
    And within 60s the page shows "98 loans"

    # demo: [voice 9s] [show source] We type appd edit, and it opens in our editor. We change front desk to upstairs, save it, and close it.
    And the library.yaml file in the editor folder contains "http://upstairs.localhost:9000"

    # demo: [voice 3.8s] [show browser + terminal] And as soon as it's closed, appd applies it.
    When the editing command is run with "edit library"
    Then the editing command's exit code is 0

    # demo: [voice 5.1s] [show browser] Give it a second, and there you go. The slips come out upstairs now.
    And within 60s the page shows "106 loans"

    # demo: [voice 11.9s] So that's how it works. One file says what your app is made of. A key has a name in there, and appd keeps the key. And you can change all of it while people are using it.
    And within 60s the page shows "118 loans"

    # demo: [voice 7.8s] Nothing was restarted, and nobody had to come in at night. And the loans that failed? Still zero.
    And within 60s the page shows "127 loans"

    # demo: [cut]
    And the page shows "0 failed"
    When the 2nd ordered request is executed on around
    Then the response payload property failed is '0' for 2nd ordered response on around
