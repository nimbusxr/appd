Feature: No key is in a composition, and none is on a device
  A component that asks a system outside is not told the key it is asked with. A composition is a file that people send each
  other, so it names a secret and never has a key written out in it. And a device that is given a component is somebody's to
  open: of the systems that the component asks it is told the names, and where one is only if the composition says that devices
  ask it by themselves, which it cannot say of one that is asked with a key. A server that asks with a key while it is cut off has
  one of its own, which was set there, and is told nothing of the cloud's.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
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
      | what              | app               | is                | message                                                                                                                                                                                                                       |
      | the key           | typed-key         | key               | the key of "provider" is written out in the composition, where everybody who has the file reads it: keep it with `appd secret <name> <value>`, and say key: { $secret: <name> }                                               |
      | a password        | typed-password    | password          | the password of "provider" is written out in the composition, where everybody who has the file reads it: keep it with `appd secret <name> <value>`, and say password: { $secret: <name> }                                     |
      | a certificate     | typed-certificate | certificate       | the certificate of "provider" is written out in the composition, where everybody who has the file reads it: keep it with `appd secret <name> --file <file>`, and say certificate: { $secret: <name> }                         |
      | a key in a header | typed-header      | headers.x-api-key | the header "x-api-key" of "provider", which looks like a key, is written out in the composition, where everybody who has the file reads it: keep it with `appd secret <name> <value>`, and say x-api-key: { $secret: <name> } |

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
  Scenario: Of a system that only the cloud asks a device is told the name, and not where it is
    Given a POST request to /_admin/apps/device-names/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                                       | roaming-lookout@1.0.0             |
      | config.outside.provider.url                    | http://provider.localhost:8789/v1 |
      | config.outside.provider.headers.accept-version | seven-of-nine                     |
    And the request is executed
    When the helper command is run with 'tell /device-names/_edge/bundle --key acceptance/keys/stranger.json --body {}'
    Then the helper command's output has a line matching '^ *"payload": "(?!.*(provider.localhost|seven-of-nine)).*outside.{6}provider.{3}[{][}][}]'

  @asvs:13.3.2
  Scenario: Of a system that devices ask by themselves a device is told where it is, and of a key at most the one that anybody may see
    # The cashier asks with a key, and is on no device.
    Given a PUT request to /_admin/apps/device-asks/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.reader.artifact                             | roaming-lookout@1.0.0                  |
      | scopes.main.components.reader.config.outside.catalogue.url         | http://models.localhost:8086/catalogue |
      | scopes.main.components.reader.config.outside.catalogue.publicKey   | anybody-may-see-this                   |
      | scopes.main.components.reader.config.outside.catalogue.embed       | true                                   |
      | scopes.back.components.cashier.artifact                            | roaming-lookout@1.0.0                  |
      | scopes.back.components.cashier.config.outside.provider.url         | http://provider.localhost:8789/v1      |
      | scopes.back.components.cashier.config.outside.provider.key.$secret | made-up/set-at-the-cloud-payments      |
    And the request is executed
    When the helper command is run with 'tell /device-asks/_edge/bundle --key acceptance/keys/stranger.json --body {}'
    Then the response status code is 200
    And the helper command's output has a line matching '^ *"payload": "(?!.*(set-at-the-cloud|provider.localhost)).*catalogue.{3}[{][^}]*anybody-may-see-this'
    And the helper command's output has a line matching '^ *"payload": ".*catalogue.{3}[{][^}]*models.localhost:8086/catalogue'

  @asvs:13.3.2
  Scenario: A machine that was enrolled to ask a system is given the component that asks it with a key, and nothing of that key
    Given a POST request to /_admin/apps/machine-asks/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                            | roaming-lookout@1.0.0             |
      | config.outside.provider.url         | http://provider.localhost:8789/v1 |
      | config.outside.provider.key.$secret | made-up/set-at-the-cloud-payments |
      | config.outside.provider.idempotent  | true                              |
    And the request is executed
    And the appd command is run with 'enrol machine-asks machine-asks-1 --key D+w6PPTgyi4Q+zW11goz5/oNYSk6QEQQaUKPZrY7Gng= --scopes main --asks provider'
    When the helper command is run with 'tell /machine-asks/_edge/bundle --key acceptance/keys/stranger.json --body {"enrolled":true}'
    Then the helper command's output has a line matching '^ *"payload": "(?!.*(set-at-the-cloud|provider.localhost)).*provider.{3}[{][^}]*asks.{3}true'

  @asvs:13.3.2
  Scenario: A component that asks with a key is on no other machine, and that is said
    Given a PUT request to /_admin/apps/machine-lacks/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.cashier.artifact                            | roaming-lookout@1.0.0             |
      | scopes.main.components.cashier.config.outside.provider.url         | http://provider.localhost:8789/v1 |
      | scopes.main.components.cashier.config.outside.provider.key.$secret | made-up/set-at-the-cloud-payments |
    And the request is executed
    And the appd command is run with 'enrol machine-lacks machine-lacks-1 --key D+w6PPTgyi4Q+zW11goz5/oNYSk6QEQQaUKPZrY7Gng= --scopes main --asks printer'
    And a 2nd ordered GET request to /_admin/apps/machine-lacks/embeds
    When the 2nd ordered request is executed
    Then the response payload properties for 2nd ordered response are:
      | enrolled.holds[0].parts.main.cashier.here | false                                                                                                                            |
      | enrolled.holds[0].parts.main.cashier.why  | it asks "provider" with a key, and a key never leaves the origin: it runs only where a server was enrolled to ask that by itself |
      | own.holds.parts.main.cashier.here         | false                                                                                                                            |

  Scenario Outline: A composition that would have <what> is refused, and says what to do
    Given a POST request to /_admin/apps/<app>/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                | roaming-lookout@1.0.0 |
      | config.outside.provider | <said>                |
    When the request is executed
    Then the response status code is 400
    And the response payload properties are:
      | error.code    | <code>                             |
      | error.message | "provider" in "outside": <message> |

    @asvs:13.3.2
    Examples:
      | what                                      | app            | said                                                                                          | code              | message                                                                                                                                                      |
      | devices ask with a key                    | refused-embed  | {"url": "https://provider.example", "key": {"$secret": "made-up/another-one"}, "embed": true} | SECRET_OFF_ORIGIN | devices are to ask it ("embed"), and devices would be given its key, and no key goes to one: the origin asks it, or a server that was given a key of its own |
      | a secret key for one that anybody may see | refused-public | {"url": "https://provider.example", "publicKey": "sk_test_made_up_5521", "embed": true}       | TYPED_KEY         | what is written as its "publicKey" begins as a secret key does: keep it with `appd secret <name> <value>`, and say key: { $secret: <name> }                  |

    Examples:
      | what                               | app             | said                                                     | code        | message                                                                                                                                    |
      | a key for nowhere                  | refused-nowhere | {"key": {"$secret": "made-up/another-one"}}              | BAD_OUTSIDE | it has a key, and no address: say "url". Where a server of your own is to ask it, that one is given both, and the composition says neither |
      | neither yes nor no to asking twice | refused-twice   | {"url": "https://provider.example", "idempotent": "yes"} | BAD_OUTSIDE | "idempotent" is true where it does a question once that is asked twice under one name (Idempotency-Key)                                    |
