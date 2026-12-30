Feature: No key is in a composition, and none is on a device
  A component that asks a system outside is not told the key it is asked with. A composition is a file that people send each
  other, so it names a secret and never has a key written out in it. And a device that is given a component is somebody's to
  open: of the systems that the component asks it is told the names, and neither where they are nor what is said to them.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |

  Scenario Outline: Whoever writes out <what> is told at once to name a secret, and the answer does not repeat it
    Given a POST request to /_admin/apps/<app>/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                     | lookout@1.0.0                     |
      | config.outside.provider.url  | http://provider.localhost:8789/v1 |
      | config.outside.provider.<is> | written-out-1843                  |
    When the request is executed
    Then the response payload properties are:
      | error.code    | TYPED_KEY |
      | error.message | <message> |

    Examples:
      | what              | app            | is                | message                                                                                                                                                                                                                       |
      | the key           | typed-key      | key               | the key of "provider" is written out in the composition, where everybody who has the file reads it: keep it with `appd secret <name> <value>`, and say key: { $secret: <name> }                                               |
      | a password        | typed-password | password          | the password of "provider" is written out in the composition, where everybody who has the file reads it: keep it with `appd secret <name> <value>`, and say password: { $secret: <name> }                                     |
      | a key in a header | typed-header   | headers.x-api-key | the header "x-api-key" of "provider", which looks like a key, is written out in the composition, where everybody who has the file reads it: keep it with `appd secret <name> <value>`, and say x-api-key: { $secret: <name> } |

  Scenario: What looks like a key is not taken in the settings of a component that devices are given
    Given a POST request to /_admin/apps/typed-setting/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact           | roaming-lookout@1.0.0 |
      | config.maps.apiKey | written-out-1843      |
    When the request is executed
    Then the response payload properties are:
      | error.code    | TYPED_KEY                                                                                                                                                                                                                                                                                      |
      | error.message | devices are given this component and its configuration, and "maps.apiKey" in it looks like a key. If it is one, keep it with `appd secret <name> <value>` and say { $secret: <name> }: the component then stays at the origin. If anybody may see it, let its name say so, as "publicKey" does |

  Scenario: A component that is held back from devices may have in its settings what it likes, and is on none
    Given a POST request to /_admin/apps/typed-held/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact           | roaming-lookout@1.0.0 |
      | embed              | false                 |
      | config.maps.apiKey | written-out-1843      |
    And the request is executed
    When the helper command is run with 'tell /typed-held/_edge/bundle --key acceptance/keys/stranger.json --body {}'
    Then the response status code is 201
    And the helper command's output has a line matching '^ *"payload": "(?!.*written-out).*typed-held'

  @asvs:13.3.2
  Scenario: A device is told the names of the systems a component asks, and not where they are
    Given a POST request to /_admin/apps/device-names/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                       | roaming-lookout@1.0.0             |
      | config.outside.provider.url                    | http://provider.localhost:8789/v1 |
      | config.outside.provider.headers.accept-version | seven-of-nine                     |
    And the request is executed
    When the helper command is run with 'tell /device-names/_edge/bundle --key acceptance/keys/stranger.json --body {}'
    Then the helper command's output has a line matching '^ *"payload": "(?!.*(provider.localhost|seven-of-nine)).*outside.{6}provider.{3}[{][}][}]'
