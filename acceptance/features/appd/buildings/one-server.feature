@cloud
Feature: A building with one edge server keeps what it confirmed, whatever becomes of the server
  A small place has one server. It is what each of three is: appd, and a store that has all that
  was confirmed. Nobody goes on for it while it is away, so each handheld decides for itself then,
  and two people may be given the same turn. But nothing anybody was told is lost. In each of these
  six people take turns on handhelds, which keep what they were told, and one at a screen of the
  building, which keeps nothing: what was done there is with the server alone until the way out is
  back. Afterwards what people were told is compared with what the cloud has.

  Background:
    Given the building command with the following properties:
      | command | mise exec -- node acceptance/cloud/edge-servers.mjs |
      | dir     | ..                                                  |
      | timeout | 8m                                                  |

  Scenario: Its program is killed three times, and it still has what it confirmed
    When the building command is run with 'try crash --servers 1 --seconds 30 --built'
    Then the building command's output has the following properties:
      | servers | 1         |
      | right   | true      |
      | failed  | undefined |
      | gone    | 0         |
      | twice   | 0         |

  Scenario: Its container is gone with its own disk, and the one that takes its place has it all from the store
    When the building command is run with 'try anew --servers 1 --seconds 40 --built'
    Then the building command's output has the following properties:
      | servers | 1         |
      | right   | true      |
      | failed  | undefined |
      | gone    | 0         |
      | twice   | 0         |

  Scenario: Another printer and another key come into the building while people print, and nothing is printed twice or not at all
    When the building command is run with 'try file --servers 1 --seconds 40 --built'
    Then the building command's output has the following properties:
      | servers | 1         |
      | right   | true      |
      | failed  | undefined |
      | gone    | 0         |
      | twice   | 0         |

  Scenario: It is given a new image, and nobody waits longer than eight seconds, not counting what Docker takes to replace the container
    When the building command is run with 'try update --servers 1 --seconds 30 --built'
    Then the building command's output has the following properties:
      | servers | 1                   |
      | right   | true                |
      | failed  | undefined           |
      | runs    | edge server, appd 2 |
      | gone    | 0                   |
      | twice   | 0                   |
