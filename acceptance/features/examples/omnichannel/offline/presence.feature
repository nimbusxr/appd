Feature: A customer shows who they are when nobody can look it up
  A shopper and a member of staff stand in a store where neither phone can reach the origin,
  the store's own machine, or each other. The shopper wants to bring something back.

  Their phone holds three things the origin signed or it signs itself: the origin's word that
  this account is signed in on this phone, the origin's copy of their order, and the shopper's
  own agreement to this one return. It shows them as a code. The store's handheld reads the
  code with its camera and checks every signature against the origin's key, with nobody to
  ask. Then it takes the item back, writes down that a refund is owed, and shows a code of its
  own: a signed receipt for the shopper's phone.

  Nothing here is settled by the two of them. When either is back, the origin checks all of it
  again, with what only it knows: whether the pass was withdrawn, whether the agreement was
  used before, and what is left of the order. It makes the refund, once, or keeps a claim.

  Here the helper's `show` holds one device's screen up to the other's camera, and its `slip` the
  other way round: the code itself is all that passes between them.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                    |
      | timeout | 3m                    |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the scene command with the following properties:
      | command | mise exec -- node |
      | dir     | scenes            |
      | timeout | 3m                |

  Scenario: A customer's phone shows who they are to a handheld, and neither can reach anything
    Given the scene command is run with 'cut-off.mjs ret-show'
    When the helper command is run with "show http://127.0.0.1:8790/@ret-show-phone/ret-show/ecommerce http://127.0.0.1:8790/@ret-show-hand/ret-show/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-show-1"
    Then the helper command's output has the following properties:
      | presented.status              | 201                               |
      | shown.status                  | 201                               |
      | shown.body.shown.subject      | acct_7f3a9c2e41b8d605             |
      | shown.body.shown.for.path     | /returns                          |
      | shown.body.shown.for.body.sku | mug                               |
      | shown.body.shown.records[0]   | ret-show/ecommerce/order/HW-21490 |

  Scenario: The member of staff takes the item back with no connection, and the refund is owed
    Given the scene command is run with 'cut-off.mjs ret-take'
    And the helper command is run with "show http://127.0.0.1:8790/@ret-take-phone/ret-take/ecommerce http://127.0.0.1:8790/@ret-take-hand/ret-take/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-take-1"
    And a POST request to /@ret-take-hand/ret-take/store-001/returns on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 1        |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for request on edge
    And the request header x-appd-presented is 'ret-take-1' for request on edge
    When the request is executed on edge
    Then the response status code is 201 on edge
    And the response payload properties for response on edge are:
      | orderId      | HW-21490 |
      | refunded     | 1305     |
      | owed         | true     |
      | stock.onHand | 6        |
    And the response header x-appd-offline is '"true"' for response on edge
    And the response header x-appd-pending matches .+ for response on edge

  Scenario: The customer's phone is given a signed receipt by the handheld
    Given the scene command is run with 'cut-off.mjs ret-slip'
    And the helper command is run with "show http://127.0.0.1:8790/@ret-slip-phone/ret-slip/ecommerce http://127.0.0.1:8790/@ret-slip-hand/ret-slip/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-slip-1"
    And a POST request to /@ret-slip-hand/ret-slip/store-001/returns on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 1        |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for request on edge
    And the request header x-appd-presented is 'ret-slip-1' for request on edge
    And the request is executed on edge
    When the helper command is run with 'slip http://127.0.0.1:8790/@ret-slip-hand/ret-slip/store-001 http://127.0.0.1:8790/@ret-slip-phone/ret-slip/ecommerce --id ret-slip-1 --as key-maya-70c3e9d2 --to key-ada-5d0c81f3'
    Then the helper command's output has the following properties:
      | shown.body.done        | true                                                                                                  |
      | read.status            | 201                                                                                                   |
      | read.body.slip.by      | ret-slip-hand                                                                                         |
      | read.body.slip.settled | false                                                                                                 |
      | read.body.slip.says    | 1 × Matte Stoneware Mug taken back. $13.05 goes back the way you paid as soon as the store is online. |

  Scenario: The refund is made once the handheld is back, and the order says who agreed and who did it
    Given the scene command is run with 'cut-off.mjs ret-back'
    And the helper command is run with "show http://127.0.0.1:8790/@ret-back-phone/ret-back/ecommerce http://127.0.0.1:8790/@ret-back-hand/ret-back/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-back-1"
    And a POST request to /@ret-back-hand/ret-back/store-001/returns on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 1        |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for request on edge
    And the request header x-appd-presented is 'ret-back-1' for request on edge
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/ret-back-hand/link on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | up | true |
    And a GET request to /ret-back/ecommerce/orders/HW-21490
    And the request header authorization is 'Bearer key-ada-5d0c81f3'
    When the 2nd ordered request is executed on edge
    And the request is executed
    Then the response payload properties for 2nd ordered response on edge are:
      | outbox.applied | 1 |
      | outbox.pending | 0 |
    And the response payload properties are:
      | history[3].event.type     | return                 |
      | history[3].event.refunded | 1305                   |
      | history[3].event.owed     | undefined              |
      | history[3].event.consent  | ret-back-1             |
      | history[3].event.by       | staff_2b90e6a17c4d83f5 |

  Scenario: The customer's own phone carries the return to the origin
    Given the scene command is run with 'cut-off.mjs ret-carry'
    And a PUT request to /_edge/nodes/ret-carry-hand on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}                           |
      | app    | ret-carry                                 |
      | scopes | ["store-001", "ecommerce"]                |
      | peers  | ["${sys:edge.url}/_mesh/ret-carry-phone"] |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/ret-carry-hand/link on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | up | false |
    And the 2nd ordered request is executed on edge
    And the helper command is run with "show http://127.0.0.1:8790/@ret-carry-phone/ret-carry/ecommerce http://127.0.0.1:8790/@ret-carry-hand/ret-carry/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-carry-1"
    And a 3rd ordered POST request to /@ret-carry-hand/ret-carry/store-001/returns on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 1        |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request on edge
    And the request header x-appd-presented is 'ret-carry-1' for 3rd ordered request on edge
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/ret-carry-hand/mesh on edge
    And the 4th ordered request is executed on edge
    And a 5th ordered POST request to /_edge/nodes/ret-carry-phone/link on edge
    And a request payload using an application/json empty content template for 5th ordered request on edge
    And the request payload properties for 5th ordered request on edge are:
      | up | true |
    And a GET request to /ret-carry/ecommerce/orders/HW-21490
    And the request header authorization is 'Bearer key-ada-5d0c81f3'
    When the 5th ordered request is executed on edge
    And the request is executed
    Then the response payload properties are:
      | history[3].event.type    | return      |
      | history[3].event.consent | ret-carry-1 |

  Scenario: With a connection the same code settles the return at once
    Given the scene command is run with 'cut-off.mjs ret-online --connected'
    And the helper command is run with "show http://127.0.0.1:8790/@ret-online-phone/ret-online/ecommerce http://127.0.0.1:8790/@ret-online-hand/ret-online/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-online-1"
    And a POST request to /@ret-online-hand/ret-online/store-001/returns on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 1        |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for request on edge
    And the request header x-appd-presented is 'ret-online-1' for request on edge
    When the request is executed on edge
    Then the response status code is 201 on edge
    And the response payload properties for response on edge are:
      | owed             | false              |
      | payment.status   | partially-refunded |
      | payment.refunded | 1305               |
    And the response header x-appd-offline is missing for response on edge

  Scenario: A handheld that is cut off takes nothing back for a customer who did not show who they are
    Given the scene command is run with 'cut-off.mjs ret-nobody'
    And a POST request to /@ret-nobody-hand/ret-nobody/store-001/returns on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 1        |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for request on edge
    When the request is executed on edge
    Then the response status code is 403 on edge
    And the response payload property error.code is "NOT_PRESENTED" for response on edge

  Scenario: What the customer agreed to is all that is done
    Given the scene command is run with 'cut-off.mjs ret-more'
    And the helper command is run with "show http://127.0.0.1:8790/@ret-more-phone/ret-more/ecommerce http://127.0.0.1:8790/@ret-more-hand/ret-more/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-more-1"
    And a POST request to /@ret-more-hand/ret-more/store-001/returns on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 2        |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for request on edge
    And the request header x-appd-presented is 'ret-more-1' for request on edge
    When the request is executed on edge
    Then the response status code is 403 on edge
    And the response payload properties for response on edge are:
      | error.code    | NOT_PRESENTED                                    |
      | error.message | this is not what was agreed to when it was shown |

  Scenario: What the customer agreed to is done once
    Given the scene command is run with 'cut-off.mjs ret-once'
    And the helper command is run with "show http://127.0.0.1:8790/@ret-once-phone/ret-once/ecommerce http://127.0.0.1:8790/@ret-once-hand/ret-once/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-once-1"
    And a POST request to /@ret-once-hand/ret-once/store-001/returns on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 1        |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for request on edge
    And the request header x-appd-presented is 'ret-once-1' for request on edge
    And the request is executed on edge
    And a 2nd ordered POST request to /@ret-once-hand/ret-once/store-001/returns on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 1        |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request on edge
    And the request header x-appd-presented is 'ret-once-1' for 2nd ordered request on edge
    When the 2nd ordered request is executed on edge
    Then the 2nd ordered response status code is 403 on edge
    And the response payload property error.message is "what was shown was already used: it is good for one request" for 2nd ordered response on edge

  Scenario: A code that was changed on its way is not believed
    Given the scene command is run with 'cut-off.mjs ret-changed'
    When the helper command is run with "show http://127.0.0.1:8790/@ret-changed-phone/ret-changed/ecommerce http://127.0.0.1:8790/@ret-changed-hand/ret-changed/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-changed-1 --change quantity=2"
    Then the helper command's output has the following properties:
      | presented.status         | 201                                                           |
      | shown.status             | 403                                                           |
      | shown.body.error.message | the consent is not signed by the device the pass was given to |

  Scenario: A copy of someone's pass is no use on another device
    Given the scene command is run with 'cut-off.mjs ret-copied'
    When the helper command is run with "show http://127.0.0.1:8790/@ret-copied-phone/ret-copied/ecommerce http://127.0.0.1:8790/@ret-copied-hand/ret-copied/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-copied-1 --sign-with acceptance/keys/stranger.json"
    Then the helper command's output has the following properties:
      | presented.status         | 201                                                           |
      | shown.status             | 403                                                           |
      | shown.body.error.message | the consent is not signed by the device the pass was given to |

  Scenario: A phone cannot show an order that is not its owner's
    Given the scene command is run with 'cut-off.mjs ret-theirs'
    When the helper command is run with "show http://127.0.0.1:8790/@ret-theirs-phone/ret-theirs/ecommerce http://127.0.0.1:8790/@ret-theirs-hand/ret-theirs/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-20001,sku=mug,quantity=1 --records ecommerce/order/HW-20001 --id ret-theirs-1"
    Then the helper command's output has the following properties:
      | presented.status          | 409     |
      | presented.body.error.code | NO_COPY |
      | shown                     | null    |

  Scenario: Someone else who picks up the phone cannot show who its owner is
    Given the scene command is run with 'cut-off.mjs ret-picked'
    When the helper command is run with "show http://127.0.0.1:8790/@ret-picked-phone/ret-picked/ecommerce http://127.0.0.1:8790/@ret-picked-hand/ret-picked/store-001 --as key-bob-92ae4b17 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-picked-1"
    Then the helper command's output has the following properties:
      | presented.status          | 503     |
      | presented.body.error.code | OFFLINE |
      | shown                     | null    |

  Scenario: The same account id from a part of the application that has nothing to do with the store is nobody there
    Given the scene command is run with 'cut-off.mjs ret-promo --promo'
    When the helper command is run with "show http://127.0.0.1:8790/@ret-promo-phone/ret-promo/promo http://127.0.0.1:8790/@ret-promo-hand/ret-promo/store-001 --as key-promo-1c7e40aa --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --id ret-promo-1"
    Then the helper command's output has the following properties:
      | presented.status         | 201                                                                       |
      | shown.status             | 403                                                                       |
      | shown.body.error.code    | NOT_PRESENTED                                                             |
      | shown.body.error.message | the account that was shown is one of "promo", and those mean nothing here |

  Scenario: Only a machine the operator enrolled can be shown who someone is
    Given the scene command is run with 'cut-off.mjs ret-stranger'
    When the helper command is run with "show http://127.0.0.1:8790/@ret-stranger-phone/ret-stranger/ecommerce http://127.0.0.1:8790/@ret-stranger-phone/ret-stranger/ecommerce --as key-ada-5d0c81f3 --to key-ada-5d0c81f3 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-stranger-1"
    Then the helper command's output has the following properties:
      | presented.status      | 201          |
      | shown.status          | 403          |
      | shown.body.error.code | NOT_ENROLLED |

  Scenario: A member of staff has to be signed in to be shown who someone is
    Given the scene command is run with 'cut-off.mjs ret-unsigned'
    When the helper command is run with "show http://127.0.0.1:8790/@ret-unsigned-phone/ret-unsigned/ecommerce http://127.0.0.1:8790/@ret-unsigned-hand/ret-unsigned/store-001 --as key-ada-5d0c81f3 --to nobody --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-unsigned-1"
    Then the helper command's output has the following properties:
      | presented.status      | 201     |
      | shown.status          | 401     |
      | shown.body.error.code | SIGN_IN |

  Scenario: Someone an application only takes at their word is given nothing to show
    Given a PUT request to /_admin/apps/ret-word/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.shop.components.catalog | {"artifact": "catalog@1.0.0"} |
    And the request is executed
    And a PUT request to /_edge/nodes/ret-word on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | ret-word        |
    And the request is executed on edge
    And a 2nd ordered GET request to /@ret-word/ret-word/shop/products on edge
    And the request header x-subject is 'acct_7f3a9c2e41b8d605' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /@ret-word/ret-word/shop/_present on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | for.scope  | shop     |
      | for.method | POST     |
      | for.path   | /returns |
    And the request header x-subject is 'acct_7f3a9c2e41b8d605' for 3rd ordered request on edge
    When the 3rd ordered request is executed on edge
    Then the 3rd ordered response status code is 409 on edge
    And the response payload property error.code is "NO_PASS" for 3rd ordered response on edge

  Scenario: A return made on a pass that was withdrawn meanwhile is not applied, and is kept as a claim
    Given the scene command is run with 'cut-off.mjs ret-withdrawn'
    And the appd command is run with 'withdraw ret-withdrawn --subject acct_7f3a9c2e41b8d605 --by fraud-desk'
    And the helper command is run with "show http://127.0.0.1:8790/@ret-withdrawn-phone/ret-withdrawn/ecommerce http://127.0.0.1:8790/@ret-withdrawn-hand/ret-withdrawn/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-withdrawn-1"
    And a POST request to /@ret-withdrawn-hand/ret-withdrawn/store-001/returns on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 1        |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for request on edge
    And the request header x-appd-presented is 'ret-withdrawn-1' for request on edge
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/ret-withdrawn-hand/link on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | up | true |
    And a GET request to /ret-withdrawn/ecommerce/orders/HW-21490
    And the request header authorization is 'Bearer key-ada-5d0c81f3'
    And a 2nd ordered GET request to /_admin/apps/ret-withdrawn/claims
    When the 2nd ordered request is executed on edge
    And the request is executed
    And the 2nd ordered request is executed
    Then the response payload properties are:
      | history[2].status | picked-up |
      | history[3]        | undefined |
    And the response payload properties for 2nd ordered response are:
      | claims[0].state  | refused                                                              |
      | claims[0].path   | /returns                                                             |
      | claims[0].reason | what was shown was withdrawn: whoever showed it has to sign in again |

  Scenario: A handheld that was told of a withdrawal goes by it when it is cut off
    Given the scene command is run with 'cut-off.mjs ret-told'
    And the appd command is run with 'withdraw ret-told --subject acct_7f3a9c2e41b8d605 --by fraud-desk'
    And a POST request to /_edge/nodes/ret-told-hand/link on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | up | true |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/ret-told-hand/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/ret-told-hand/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    When the helper command is run with "show http://127.0.0.1:8790/@ret-told-phone/ret-told/ecommerce http://127.0.0.1:8790/@ret-told-hand/ret-told/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-told-1"
    Then the helper command's output has the following properties:
      | presented.status         | 201                                                                  |
      | shown.status             | 403                                                                  |
      | shown.body.error.message | what was shown was withdrawn: whoever showed it has to sign in again |

  Scenario: The same thing taken back at two counters is refunded once, and the other is a claim
    Given the scene command is run with 'cut-off.mjs ret-twice --handhelds 2'
    And the helper command is run with "show http://127.0.0.1:8790/@ret-twice-phone/ret-twice/ecommerce http://127.0.0.1:8790/@ret-twice-hand/ret-twice/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=2 --records ecommerce/order/HW-21490 --id ret-twice-1"
    And the helper command is run with "show http://127.0.0.1:8790/@ret-twice-phone/ret-twice/ecommerce http://127.0.0.1:8790/@ret-twice-hand-2/ret-twice/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=2 --records ecommerce/order/HW-21490 --id ret-twice-2"
    And a POST request to /@ret-twice-hand/ret-twice/store-001/returns on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 2        |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for request on edge
    And the request header x-appd-presented is 'ret-twice-1' for request on edge
    And the request is executed on edge
    And a 2nd ordered POST request to /@ret-twice-hand-2/ret-twice/store-001/returns on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 2        |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request on edge
    And the request header x-appd-presented is 'ret-twice-2' for 2nd ordered request on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/ret-twice-hand/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | true |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /_edge/nodes/ret-twice-hand-2/link on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | up | true |
    And a GET request to /ret-twice/ecommerce/orders/HW-21490
    And the request header authorization is 'Bearer key-ada-5d0c81f3'
    And a 2nd ordered GET request to /_admin/apps/ret-twice/claims
    When the 4th ordered request is executed on edge
    And the request is executed
    And the 2nd ordered request is executed
    Then the response payload properties are:
      | history[3].event.consent  | ret-twice-1 |
      | history[3].event.refunded | 2610        |
      | history[4]                | undefined   |
    And the response payload properties for 2nd ordered response are:
      | claims[0].state  | refused                                      |
      | claims[0].reason | order HW-21490 has 0 of "mug" left to return |
      | claims[1]        | undefined                                    |

  Scenario: A return for more than the store lets a cut-off device owe waits for a connection
    Given the scene command is run with 'cut-off.mjs ret-limit --quantity 20'
    And the helper command is run with "show http://127.0.0.1:8790/@ret-limit-phone/ret-limit/ecommerce http://127.0.0.1:8790/@ret-limit-hand/ret-limit/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=20 --records ecommerce/order/HW-21490 --id ret-limit-1"
    And a POST request to /@ret-limit-hand/ret-limit/store-001/returns on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 20       |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for request on edge
    And the request header x-appd-presented is 'ret-limit-1' for request on edge
    When the request is executed on edge
    Then the response status code is 409 on edge
    And the response payload property error.message is "a return of $261.00 has to wait until the store is online: without it, the most is $200.00" for response on edge

  Scenario: The handheld does not keep the customer's order once it has asked the origin
    Given the scene command is run with 'cut-off.mjs ret-forget'
    And the helper command is run with "show http://127.0.0.1:8790/@ret-forget-phone/ret-forget/ecommerce http://127.0.0.1:8790/@ret-forget-hand/ret-forget/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-forget-1"
    And a POST request to /@ret-forget-hand/ret-forget/store-001/returns on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | orderId  | HW-21490 |
      | sku      | mug      |
      | quantity | 1        |
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for request on edge
    And the request header x-appd-presented is 'ret-forget-1' for request on edge
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/ret-forget-hand/link on edge
    And a request payload using an application/json empty content template for 2nd ordered request on edge
    And the request payload properties for 2nd ordered request on edge are:
      | up | true |
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/ret-forget-hand/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered GET request to /@ret-forget-hand/ret-forget/store-001/handheld/return/HW-21490 on edge
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request on edge
    When the 4th ordered request is executed on edge
    Then the response payload property panels[0].blocks[0].notice.text is 'There is no order with that code on this device.' for 4th ordered response on edge

  Scenario: The origin takes what a customer showed only from a machine the operator enrolled
    Given the scene command is run with 'cut-off.mjs ret-unenrolled'
    And a GET request to /_admin/apps/ret-unenrolled/claims
    When the helper command is run with 'replay ret-unenrolled store-001 POST /returns --key acceptance/keys/stranger.json --id 7c1f0a3e-52b4-4c60-9d7e-3a8b6f2e1d90 --body orderId=HW-21490,sku=mug --as staff_2b90e6a17c4d83f5 --presented APPD1:ANY'
    And the request is executed
    Then the helper command's output has the following properties:
      | status          | 403          |
      | replay          | refused      |
      | body.error.code | NOT_ENROLLED |
    And the response payload properties are:
      | claims[0].state  | refused                                                                         |
      | claims[0].reason | only a machine the operator enrolled for this scope can be shown who someone is |

  Scenario: The shopper's own page makes the code, with no connection
    Given the scene command is run with 'cut-off.mjs ret-page --whole'
    And the shop web app with the following properties:
      | url                                                | ${sys:edge.url}/@ret-page-phone/ret-page/ecommerce |
      | device                                             | iPhone 15                                          |
      | local storage.appd:ret-page/ecommerce/shop:session | key-ada-5d0c81f3                                   |
    And the "/shop/order/HW-21490" page is opened
    And the page shows "Offline. This device goes on working."
    When the "Return Matte Stoneware Mug" button is clicked
    Then the "Your code" element is shown
    And the page shows "Show this to a member of staff at Hartwell Mission Street."

  Scenario: The member of staff sees who is there and what for, and takes it back on the handheld
    Given the scene command is run with 'cut-off.mjs ret-hand --whole'
    And the helper command is run with "show http://127.0.0.1:8790/@ret-hand-phone/ret-hand/ecommerce http://127.0.0.1:8790/@ret-hand-hand/ret-hand/store-001 --as key-ada-5d0c81f3 --to key-maya-70c3e9d2 --for store-001/returns --body orderId=HW-21490,sku=mug,quantity=1 --records ecommerce/order/HW-21490 --id ret-hand-1"
    And the handheld web app with the following properties:
      | url                                                    | ${sys:edge.url}/@ret-hand-hand/ret-hand/store-001 |
      | device                                                 | iPhone 15                                         |
      | local storage.appd:ret-hand/store-001/handheld:session | key-maya-70c3e9d2                                 |
    And the "/handheld/shown/ret-hand-1" page is opened
    And the page shows "Ada Lovelace is here"
    And the page shows "Return from order HW-21490"
    When the "Take it back" button is clicked
    Then the page shows "Taken back. $13.05 goes back to them as soon as the store is online."
    And the "Receipt code" element is shown
    And the page shows "Offline. 1 change will be sent when you are back."
