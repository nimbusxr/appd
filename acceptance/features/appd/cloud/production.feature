@cloud
Feature: Running in production
  A store runs as processes in two zones of a region, behind load balancers, with what they write kept
  by machines in this region and in another. Processes come and go, a zone or a whole region
  can be lost, and the store goes on trading without anybody stepping in. Each of these is a cloud
  of its own, with one new store that sells at six POS terminals and online throughout. Afterwards
  its books are compared with what people were told: whatever was confirmed to somebody is in them.
  What happens to a cloud is said as Docker Compose has it (acceptance/cloud/compose.yaml).

  Background:
    Given the trade command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs -- node acceptance/cloud/trade.mjs --compose acceptance/compositions/retail.json |
      | dir     | ..                                                                                                                          |
      | timeout | 8m                                                                                                                          |
    And the crowd command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs -- node acceptance/cloud/crowd.mjs --compose acceptance/compositions/retail.json |
      | dir     | ..                                                                                                                          |
      | timeout | 8m                                                                                                                          |
    And the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |
    And the outage command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: New versions are released while people shop, and nobody is shown an old one after somebody saw the new
    When the crowd command is run with 'crowded-store --people 48 --seconds 12 --pace 500 --releases 8'
    Then the crowd command's output has the following properties:
      | missing | 0 |
      | twice   | 0 |
      | older   | 0 |

  Scenario: One process after the other is killed while people shop, whichever of them decides which versions run, and nobody waits until its lease is over
    When the crowd command is run with 'deciding-store --people 48 --seconds 12 --pace 1000 --patience 10 --during "wait 3; crash appd-east-a; wait 8; crash appd-east-b; wait 8"'
    Then the crowd command's output has the following properties:
      | missing | 0 |
      | twice   | 0 |
      | older   | 0 |
      | tooLong | 0 |

  Scenario: Everything around each process is killed with it and started again, and nobody waits until its lease is over
    When the crowd command is run with 'whole-store --people 48 --seconds 12 --pace 1000 --patience 10 --during "wait 3; kill appd-east-a; start appd-east-a; wait 8; kill appd-east-b; start appd-east-b; wait 8"'
    Then the crowd command's output has the following properties:
      | missing | 0 |
      | twice   | 0 |
      | older   | 0 |
      | tooLong | 0 |

  Scenario: Processes are added while a store trades, and taken away again
    When the trade command is run with 'busy-store --seconds 15 --during "up -d --no-deps appd-east-a-2 appd-east-b-2; until trading; stop appd-east-a-2 appd-east-b-2; until trading"'
    Then the trade command's output has the following properties:
      | missing.sales  | 0    |
      | missing.orders | 0    |
      | agree          | true |
      | twice          | 0    |
      | refused        | {}   |

  Scenario: Every process makes way for a new one while a store trades, as where a new version of appd is installed
    When the trade command is run with 'renewed-store --seconds 15 --during "up -d --no-deps --force-recreate --wait appd-east-a; until trading; up -d --no-deps --force-recreate --wait appd-east-b; until trading"'
    Then the trade command's output has the following properties:
      | missing.sales  | 0    |
      | missing.orders | 0    |
      | agree          | true |
      | twice          | 0    |
      | refused        | {}   |

  Scenario: Every process is killed at once
    When the trade command is run with 'killed-store --seconds 15 --during "crash appd-east-a appd-east-b; until trading"'
    Then the trade command's output has the following properties:
      | missing.sales  | 0    |
      | missing.orders | 0    |
      | agree          | true |
      | twice          | 0    |
      | refused        | {}   |

  Scenario: A zone is lost, and comes back
    When the trade command is run with 'zone-store --seconds 15 --during "kill appd-east-b balancer-east-b; until trading; start appd-east-b balancer-east-b; until trading"'
    Then the trade command's output has the following properties:
      | missing.sales  | 0    |
      | missing.orders | 0    |
      | agree          | true |
      | twice          | 0    |
      | refused        | {}   |

  # (Whoever starts a cloud waits until its entrance says that somebody is there. What they do next is to manage it.)
  Scenario: The server at a cloud's entrance is lost, and once it is back it lets in whoever manages the cloud as soon as everybody else
    When the trade command is run with 'entrance-store --seconds 15 --during "kill entry; up -d --no-deps --wait entry; ask /_admin/apps/entrance-store 20; until trading"'
    Then the trade command's output has the following properties:
      | missing.sales            | 0    |
      | missing.orders           | 0    |
      | agree                    | true |
      | twice                    | 0    |
      | refused                  | {}   |
      | happened[2].answered.200 | 20   |

  # (In a cloud of its own, where nobody has the address of one server more. It is told to stop after five seconds.)
  Scenario: A server that was given another key does not start beside the others, and says what to do
    Given the server command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs -- docker compose run --rm --no-deps -T -e WORKERD_CLUSTER_KEY=not-the-key-that-the-others-have --entrypoint timeout appd-east-a-2 |
      | dir     | ..                                                                                                                                                                            |
      | timeout | 3m                                                                                                                                                                            |
    When the server command is run with '--preserve-status 5 sh /usr/local/bin/keeper.sh'
    Then the server command's output has a line matching 'not started: whoever runs at [0-9.:, ]+ has another WORKERD_CLUSTER_KEY\. Give this one the same'

  Scenario: A store is moved to another region
    When the trade command is run with 'moved-store --seconds 15 --during "run --rm setup prefers west; until west"'
    Then the trade command's output has the following properties:
      | missing.sales  | 0                |
      | missing.orders | 0                |
      | agree          | true             |
      | twice          | 0                |
      | refused        | {}               |
      | regions        | ["east", "west"] |

  Scenario: Each region has times of its own, and moving away loses none of what was measured before
    Given the own-cloud command is run with "times-regions"
    And a PUT request to /_admin/apps/times-regions/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.steps.artifact | two-steps@1.0.0 |
    And the request is executed
    And a 2nd ordered GET request to /times-regions/main/steps
    And the 2nd ordered request is executed
    And the outage command is run with "until /_admin/apps/times-regions/times times.main/steps.places.east.answered.total=1"
    And a 3rd ordered GET request to /times-regions/main/steps
    When the outage command is run with 'happens times-regions "run --rm setup prefers west"'
    And the outage command is run with "until /times-regions/_health headers.x-appd-region=west --steady 2"
    And the 3rd ordered request is executed
    And the helper command is run with "until /_admin/apps/times-regions/times times.main/steps.places.west.answered.total=1"
    Then the response header x-appd-region is "east" for 2nd ordered response
    And the response header x-appd-region is "west" for 3rd ordered response
    And the helper command's output has the following properties:
      | times.main/steps.places.east.answered.total | 1 |
      | times.main/steps.places.west.answered.total | 1 |

  Scenario: A region is lost, its stores go on in the other with everything they had, and come home after it
    When the trade command is run with 'lost-store --seconds 15 --during "lose east; until west; back east; until east"'
    Then the trade command's output has the following properties:
      | missing.sales  | 0                        |
      | missing.orders | 0                        |
      | agree          | true                     |
      | twice          | 0                        |
      | refused        | {}                       |
      | regions        | ["east", "west", "east"] |

  Scenario: A web app is released while the other region is gone, and a browser is given it when this one is lost after that
    Given the own-cloud command is run with "release-region opening-hours"
    And the outage command is run with 'happens release-region "lose west"'
    And a PUT request to /_admin/artifacts/opening-hours/1.0.0
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | manifest | {"name":"opening-hours","version":"1.0.0","files":{"index.html":{"type":"text/html","bytes":42}}} |
      | files    | PHRpdGxlPk9wZW5pbmcgaG91cnM8L3RpdGxlPk9wZW4gZnJvbSBuaW5l                                          |
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/release-region/composition
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | scopes.main.components.steps.artifact | two-steps@1.0.0     |
      | scopes.main.components.steps.web      | opening-hours@1.0.0 |
    And the 2nd ordered request is executed
    And the outage command is run with 'happens release-region "back west"'
    And the outage command is run with "until /_admin/artifacts/opening-hours/1.0.0 everywhere=true"
    And a 3rd ordered GET request to /release-region/main/steps
    And the request header accept is "text/html" for 3rd ordered request
    When the outage command is run with 'happens release-region "lose east"'
    And the outage command is run with "until /release-region/_health headers.x-appd-region=west --steady 2"
    And the 3rd ordered request is executed
    Then the response status code is 201
    And the response payload properties are:
      | everywhere | false |
    And the 2nd ordered response status code is 200
    And the response header x-appd-region is "west" for 3rd ordered response
    And the response body contains "Open from nine" for 3rd ordered response

  Scenario: An application moves to the other region, and a page that was open hears of a change there after a quiet minute
    Given the own-cloud command is run with "open-page"
    And a PUT request to /_admin/apps/open-page/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.accounts.artifact      | accounts@1.0.0                                                 |
      | scopes.main.components.desk.artifact          | shell@1.0.0                                                    |
      | scopes.main.components.desk.web               | hartwell-web@1.0.0                                             |
      | scopes.main.components.placard.artifact       | placard@1.0.0                                                  |
      | scopes.main.components.placard.config.screens | [{"at":"home","title":"Desk"}]                                 |
      | scopes.main.components.placard.config.panels  | [{"id":"lift","screen":"home","slot":"main","placard":"lift"}] |
    And the request is executed
    And a 2nd ordered PUT request to /open-page/main/placards/lift
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | says | The lift works |
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /open-page/main/placards/lift
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | says | The lift is out again |
    And the desk web app with the following properties:
      | url | ${sys:host.url}/open-page/main |
    And the "/desk" page is opened
    And the page shows "The lift works"
    And the outage command is run with 'happens open-page "run --rm setup prefers west"'
    And the outage command is run with "until /open-page/_health headers.x-appd-region=west --steady 60 --within 120"
    When the 3rd ordered request is executed
    Then within 5s the page shows "The lift is out again"
    And the response header x-appd-region is "east" for 2nd ordered response
    And the response header x-appd-region is "west" for 3rd ordered response

  Scenario: A region is cut off and runs on alone, and what it was doing is done once
    When the trade command is run with 'cut-off-store --seconds 15 --during "exec lines down east; until west; exec lines up; until east"'
    Then the trade command's output has the following properties:
      | missing.sales  | 0                        |
      | missing.orders | 0                        |
      | agree          | true                     |
      | twice          | 0                        |
      | refused        | {}                       |
      | regions        | ["east", "west", "east"] |

  Scenario: A region is cut off while the POS terminals sell through their store's own machine, and every shirt leaves the shelf once
    When the trade command is run with 'own-machine-store --seconds 15 --store http://127.0.0.1:8790 --during "exec lines down east; until west; exec lines up; until east"'
    Then the trade command's output has the following properties:
      | missing.sales  | 0    |
      | missing.orders | 0    |
      | agree          | true |
      | twice          | 0    |
      | refused        | {}   |
      | claims         | 0    |

  Scenario: A region is lost while the POS terminals sell through their store's own machine, and they sell on
    When the trade command is run with 'own-machine-killed --seconds 15 --store http://127.0.0.1:8790 --during "lose east; until west; back east; until east"'
    Then the trade command's output has the following properties:
      | missing.sales  | 0    |
      | missing.orders | 0    |
      | agree          | true |
      | twice          | 0    |
      | refused        | {}   |
      | claims         | 0    |
