Feature: One application watches another and steers its releases, as far as it was let
  Whoever answers for several applications wants to see how each is doing in one place, and to
  pull back what does harm. That place is an application like any other. Nobody hands it a key:
  its host signs what one of its components asks, and the operator of the application that is
  watched says which component of which application may look at what there, and steer what. What
  is not said is refused, and what was said can be taken back.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |
    And the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |
    And the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 3m                |

  Scenario: A component sees what runs in another application, and what came of it
    Given the scene command is run with 'rollout.mjs watched steer-look --look main/steps,main/weather'
    And a POST request to /steer-look-mission/main/ask
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | system       | watched |
      | path         | /look   |
      | body.minutes | 60      |
    When the request is executed
    Then the response status code is 201
    And the response payload properties are:
      | releases['main/weather'].artifact                                          | pinner@1.0.0     |
      | releases['main/weather'].variants.next.percent                             | 10               |
      | releases['main/weather'].variants.next.named                               | 1                |
      | releases['main/weather'].steer                                             | false            |
      | says['main/steps'].taken                                                   | Both steps taken |
      | counts['main/steps'].taken.total                                           | 1                |
      | counts['main/steps'].taken.arms['main/weather']['main/weather~next@1.0.0'] | 1                |

  @asvs:8.2.2
  Scenario: It sees nothing of a component it may not look at, not even that numbers differ by it
    Given the scene command is run with 'rollout.mjs watched steer-less --look main/steps'
    And a POST request to /steer-less-mission/main/ask
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | system       | watched |
      | path         | /look   |
      | body.minutes | 60      |
    When the request is executed
    Then the response status code is 201
    And the response payload properties are:
      | releases['main/weather']                        | undefined |
      | releases['main/board']                          | undefined |
      | counts['main/steps'].taken.total                | 1         |
      | counts['main/steps'].taken.arms['main/weather'] | undefined |

  @asvs:8.2.2
  Scenario: It sees whether the machines of a scope are heard from, and nothing of the other scopes' machines
    Given the scene command is run with 'rollout.mjs watched steer-machines --template --machines --nodes main'
    And a POST request to /steer-machines-mission/main/ask
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | system       | watched |
      | path         | /look   |
      | body.minutes | 60      |
    When the request is executed
    Then the response status code is 201
    And the response payload properties are:
      | nodes[0].name    | steer-machines-both |
      | nodes[0].scopes  | ["main"]            |
      | nodes[0].current | true                |
      | nodes[0].key     | undefined           |
      | nodes[1]         | undefined           |

  Scenario: A machine that never asked for anything is told apart from one that is up to date
    Given the scene command is run with 'rollout.mjs watched steer-never --template --machines --nodes other'
    And a POST request to /steer-never-mission/main/ask
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | system       | watched |
      | path         | /look   |
      | body.minutes | 60      |
    When the request is executed
    Then the response status code is 201
    And the response payload properties are:
      | nodes[0].current | true  |
      | nodes[1].asked   | null  |
      | nodes[1].current | false |

  @asvs:13.2.2
  Scenario: Whoever may look at every component is not thereby told of its machines
    Given the scene command is run with 'rollout.mjs watched steer-no-machines --template --machines --look *'
    And a POST request to /steer-no-machines-mission/main/ask
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | system       | watched |
      | path         | /look   |
      | body.minutes | 60      |
    When the request is executed
    Then the response status code is 201
    And the response payload properties are:
      | counts['main/steps'].taken.total | 1    |
      | nodes                            | null |

  @asvs:8.3.1
  Scenario: A component that was not let in sees nothing
    Given the scene command is run with 'rollout.mjs watched steer-nobody '
    And a POST request to /steer-nobody-mission/main/ask
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | system       | watched |
      | path         | /look   |
      | body.minutes | 60      |
    When the request is executed
    Then the response status code is 403
    And the response payload properties are:
      | error.message | "steer-nobody" lets in no such component |

  Scenario: It pulls a version back, and the application writes down who did
    Given the scene command is run with 'rollout.mjs watched steer-pull --steer main/weather'
    When the scene command is run with 'rollout.mjs press steer-pull pull'
    Then the scene command's output has the following properties:
      | said.status  | 201                           |
      | said.changed | true                          |
      | offered      | nobody                        |
      | components   | 3                             |
      | steered      | 1                             |
      | by           | steer-pull-mission/main/panel |
      | for          | robin                         |

  Scenario: It offers a version to more people
    Given the scene command is run with 'rollout.mjs watched steer-share --steer main/weather'
    When the scene command is run with 'rollout.mjs press steer-share share --percent 50'
    Then the scene command's output has the following properties:
      | said.status | 201 |
      | offered     | 50  |

  @asvs:8.3.1 @asvs:13.2.2
  Scenario: What it may only look at it cannot steer
    Given the scene command is run with 'rollout.mjs watched steer-only --look main/weather'
    When the scene command is run with 'rollout.mjs press steer-only pull'
    Then the scene command's output has the following properties:
      | said.status | 403                                                                      |
      | said.error  | steer-only-mission/main/panel may not steer main/weather of "steer-only" |
      | offered     | 10                                                                       |
      | steered     | 0                                                                        |

  Scenario: What a scope has from a template is seen in it, and steered in the template for every scope that has it
    Given the scene command is run with 'rollout.mjs watched steer-template --template --look main/weather --steer every/weather'
    When the scene command is run with 'rollout.mjs press steer-template pull'
    Then the scene command's output has the following properties:
      | said.status  | 201    |
      | said.changed | true   |
      | offered      | nobody |
      | elsewhere    | nobody |

  Scenario: One scope's part of a template is not steered by itself, and whoever tries is told where
    Given the scene command is run with 'rollout.mjs watched steer-inherited --template --steer main/weather'
    When the scene command is run with 'rollout.mjs press steer-inherited pull --here'
    Then the scene command's output has the following properties:
      | said.status | 404                                                                                              |
      | said.error  | scope "main" has "weather" from "every": change it there, for every scope that has it from there |
      | offered     | 10                                                                                               |
      | elsewhere   | 10                                                                                               |

  Scenario: What was decided on an old screen is not done
    Given the scene command is run with 'rollout.mjs watched steer-old --steer main/weather'
    When the scene command is run with 'rollout.mjs press steer-old share --percent 50 --meanwhile share'
    Then the scene command's output has the following properties:
      | said.status | 412                                                                  |
      | said.error  | "weather" changed since: look again, and decide on what is there now |
      | offered     | 25                                                                   |

  Scenario: A bad version is pulled back though somebody has just offered it to more people
    Given the scene command is run with 'rollout.mjs watched steer-bad --steer main/weather'
    When the scene command is run with 'rollout.mjs press steer-bad pull --meanwhile share'
    Then the scene command's output has the following properties:
      | said.status | 201    |
      | offered     | nobody |

  Scenario: Asked again after the version was pulled, an earlier press does not bring it back
    Given the scene command is run with 'rollout.mjs watched steer-again'
    When the scene command is run with 'rollout.mjs press steer-again share --percent 50 --again'
    Then the scene command's output has the following properties:
      | said.first  | 200    |
      | said.status | 200    |
      | said.other  | 400    |
      | offered     | nobody |
      | steered     | 1      |

  @isolated
  Scenario: A press is done once though whatever ran the panel died before it heard so
    Given the own-cloud command is run with "steer-died-mission"
    And the scene command is run with 'rollout.mjs watched steer-died --steer main/weather'
    When the scene command is run with 'rollout.mjs press steer-died pull --died'
    Then the scene command's output has the following properties:
      | said.status  | 201    |
      | said.changed | true   |
      | offered      | nobody |
      | steered      | 1      |

  @asvs:8.3.2
  Scenario: Whoever is shut out is refused from then on
    Given the scene command is run with 'rollout.mjs watched steer-out --steer main/weather'
    And the appd command is run with 'shut-out steer-out panel'
    When the scene command is run with 'rollout.mjs press steer-out pull'
    Then the scene command's output has the following properties:
      | said.status | 403 |
      | offered     | 10  |

  @asvs:8.3.1 @asvs:13.2.1
  Scenario: Whoever says it is a component that was let in, and cannot sign as its host, is refused
    Given the scene command is run with 'rollout.mjs watched steer-forged --steer main/weather'
    And a POST request to /steer-forged/_steer/look
    And the request header x-appd-component is 'steer-forged-mission/main/panel'
    And a request payload using an application/json empty content template
    When the request is executed
    Then the response status code is 403
    And the response payload properties are:
      | error.message | "steer-forged" lets in no such component |
