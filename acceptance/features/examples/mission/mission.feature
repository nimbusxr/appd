Feature: Mission control: how things go for the people a shop is there for, and who does something about it
  Whoever answers for a shop and for a distribution center sees in one place how customers and team
  members fare, what the teams are trying to make it better, and what all of it rests on. It is an
  application of its own (examples/mission) and holds three layers apart that belong together:
  what the company wants for people, what one team can move, and what a service promises. Each
  has its own people, and only they have the buttons.

  Background:
    Given the mission command with the following properties:
      | command | mise exec -- node mission.mjs |
      | dir     | scenes                        |
      | timeout | 4m                            |
    And the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |

  Scenario: What a team tries is judged by what it does for customers and for team members, over the time agreed for it
    Given the mission command is run with 'open mission-trial --trial 50'
    And the mission command is run with 'shop mission-trial --people 100'
    When the mission command is run with 'see mission-trial noor product/trial/no-rush-first'
    Then the mission command's output has the following properties:
      | says[0]    | Day 1 of 14        |
      | buttons[0] | Go on until day 14 |
      | buttons[1] | End it now         |
    And the mission command's output has a line matching '"[\d.]+ of 100 finish their order. Without it, [\d.]+ do."'
    And the mission command's output has a line matching '"100 of 100 parcels can wait until morning. Without it, 0 can."'

  Scenario: A trial that is past its agreed limit ends by itself, though nobody looks
    Given the mission command is run with 'open mission-limit --trial 50'
    And the mission command is run with 'see mission-limit noor product/trial/no-rush-first'
    And the mission command is run with 'shop mission-limit --hurry 100'
    When the mission command is run with 'decided mission-limit Ended'
    And the mission command is run with 'shop mission-limit --people 20'
    Then the mission command's output has the following properties:
      | ['$5'].people         | 20        |
      | ['$0, 7 days'].people | undefined |

  Scenario: The team whose trial it is ends it, and the shop goes on without it
    Given the mission command is run with 'open mission-ended --trial 50'
    When the mission command is run with 'press mission-ended noor product/trial/no-rush-first End'
    And the mission command is run with 'shop mission-ended --people 20'
    Then the mission command's output has the following properties:
      | ['$5'].people         | 20        |
      | ['$0, 7 days'].people | undefined |

  @asvs:8.2.1
  Scenario: Whoever answers for everything sees what a team tries, and cannot end it for them
    Given the mission command is run with 'open mission-theirs --trial 50'
    When the mission command is run with 'try mission-theirs amara product/trial/no-rush-first End noor'
    Then the mission command's output has the following properties:
      | status   | 403        |
      | theirs   | []         |
      | still[1] | End it now |

  Scenario: A release that nobody said anything about is shown as one
    Given the mission command is run with 'open mission-unsaid --carrier 50'
    When the mission command is run with 'see mission-unsaid amara home'
    Then the mission command's output has the following properties:
      | marks['Shop shipping, carrier'] | For 50 of 100 people |
    And the mission command's output contains 'Nobody has said who this is for'

  @isolated
  Scenario: When a promise is about to break, the version that does it is named to whoever is on call
    Given the own-cloud command is run with "mission-slow mission-slow-shop"
    And the mission command is run with 'open mission-slow --carrier 50'
    And the mission command is run with 'shop mission-slow'
    When the mission command is run with 'see mission-slow teo technical/checkout-in-time'
    Then the mission command's output has the following properties:
      | buttons[0] | Pull back the new shipping (carrier) |
      | buttons[1] | I'm on it                            |
    And the mission command's output contains 'It is the new shipping (carrier). For everybody else it is as it was.'

  @isolated
  Scenario: Whoever is on call pulls that version back, and it is written down
    Given the own-cloud command is run with "mission-back mission-back-shop"
    And the mission command is run with 'open mission-back --carrier 50'
    And the mission command is run with 'shop mission-back'
    When the mission command is run with 'press mission-back teo technical/checkout-in-time Pull'
    And the mission command is run with 'see mission-back teo needs'
    Then the mission command's output has the following properties:
      | says[0] | Nothing needs you now |
    And the mission command's output has a line matching '"Pulled back the new shipping .carrier.": "just now"'

  @isolated
  Scenario: What a team wants for customers shows that a promise beneath it is about to break
    Given the own-cloud command is run with "mission-risk mission-risk-shop"
    And the mission command is run with 'open mission-risk --carrier 50'
    And the mission command is run with 'shop mission-risk'
    When the mission command is run with 'see mission-risk noor product'
    Then the mission command's output has the following properties:
      | marks['Finish their order'] | At risk |

  Scenario: Leaders say what they aim for next
    Given the mission command is run with 'open mission-aim'
    When the mission command is run with 'press mission-aim amara business/come-back Aim'
    And the mission command is run with 'see mission-aim amara needs'
    Then the mission command's output has the following properties:
      | says[0] | Nothing needs you now |
    And the mission command's output has a line matching '"Set next quarter.s aim for Customers come back at 36": "just now"'

  Scenario: A tablet that loses its connection has the last numbers, though nobody opened them there, and no buttons
    Given the mission command is run with 'open mission-dark --trial 50 --tablet'
    And the mission command is run with 'shop mission-dark --people 40'
    And the mission command is run with 'see mission-dark noor product'
    And the mission command is run with 'signal mission-dark --off'
    When the mission command is run with 'see mission-dark noor product/trial/no-rush-first --tablet'
    Then the mission command's output has the following properties:
      | says[0] | Day 1 of 14 |
      | kept    | 0           |
      | buttons | []          |
    And the mission command's output contains 'It can be decided once there is a connection.'
    And the mission command's output has a line matching '"[\d.]+ of 100 finish their order. Without it, [\d.]+ do."'

  Scenario: Somebody first opened a tablet while it had no connection, and the next time it has the last numbers too
    Given the mission command is run with 'open mission-first --trial 50 --tablet --dark'
    And the mission command is run with 'shop mission-first --people 40'
    And the mission command is run with 'see mission-first noor product'
    And the mission command is run with 'signal mission-first --off'
    When the mission command is run with 'see mission-first noor product/trial/no-rush-first --tablet'
    Then the mission command's output has the following properties:
      | says[0] | Day 1 of 14 |

  Scenario: When the shop cannot be reached, mission control stands, and says how old its numbers are
    Given the mission command is run with 'open mission-alone'
    And the mission command is run with 'shop mission-alone --people 40'
    And the mission command is run with 'see mission-alone noor home'
    And the mission command is run with 'lose mission-alone'
    When the mission command is run with 'see mission-alone noor home'
    Then the mission command's output has a line matching '"Shop: does not answer. Heard .*"'
    And the mission command's output has a line matching '"Finish their order": "[\d.]+ of 100"'

  Scenario: What a distribution center does for its customers and its people stands beside the shop's numbers
    Given the mission command is run with 'center mission-center'
    When the mission command is run with 'see mission-center amara product'
    Then the mission command's output has the following properties:
      | numbers['Have it when we promised']       | 50 of 100  |
      | numbers['Clear the dock within the hour'] | 100 of 100 |

  @waits
  Scenario: A distribution center that loses its line is said to be offline, on every screen
    Given the mission command is run with 'center mission-line --idle'
    And the mission command is run with 'machines mission-line'
    And the mission command is run with 'line mission-line columbus --off'
    When the mission command is run with 'see mission-line teo technical'
    Then the mission command's output has the following properties:
      | marks['Reno'] | In step |
    And the mission command's output has a line matching '"Columbus": "Offline for \d+ minutes?"'
    And the mission command's output has a line matching '"Columbus is offline. Last heard \d+ minutes? ago"'

  @waits
  Scenario: Once its line is back it is in step again
    Given the mission command is run with 'center mission-line-back --idle'
    And the mission command is run with 'machines mission-line-back'
    And the mission command is run with 'line mission-line-back columbus --off'
    When the mission command is run with 'line mission-line-back columbus --on'
    Then the mission command's output has the following properties:
      | state | In step                          |
      | text  | Distribution center, one machine |
      | says  | null                             |

  Scenario: An outcome has a page of its own, with what is tried for it and what it depends on
    Given the mission command is run with 'open mission-pages --trial 25'
    And the mission web app with the following properties:
      | url | ${sys:host.url}/mission-pages/main |
    And the "/office" page of the mission web app is opened
    And the "Badge number" field is filled with '"2002"'
    And the "PIN" field is filled with '"2002"'
    And the "Sign in" button is clicked
    When the "Product" link is clicked
    And the "Finish their order" link is clicked
    Then the "/office/product/finish-order" page is shown
    And the page shows "No-rush delivery first"
    And the page shows "Checkout answers within a second"
    And the page has no script errors

  @cloud
  Scenario: A region is lost while people shop and a trial is ended, and every number is right
    Given the cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs -- node acceptance/scenes/mission.mjs |
      | dir     | ..                                                                               |
      | timeout | 8m                                                                               |
    When the cloud command is run with 'region mission-region --trial 25 --people 80'
    Then the cloud command's output has the following properties:
      | from           | east   |
      | to             | west   |
      | pressed        | 200    |
      | pulled         | 1      |
      | offered        | nobody |
      | missing.orders | 0      |
      | missing.bags   | 0      |
