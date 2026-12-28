Feature: Variants and audiences
  A component can run in more than one version or configuration at once, each for part of
  the traffic, and can be offered to some people only. Nothing is deployed to do it: a variant
  is installed beside the component, given an audience, and later promoted or removed. A
  request says who it is for in the x-subject header; it is given one side of every such
  component where it enters and keeps that side through every component it passes.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: A variant is given to its audience and the component itself to everyone else
    Given a PUT request to /_admin/apps/var-audience/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/var-audience/scopes/ecommerce/components
    And a request payload using an application/json sale.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/var-audience/scopes/ecommerce/components/sale/variants/next
    And a request payload using an application/json bigger-for-ada.json resource for 3rd ordered request
    And a 4th ordered POST request to /var-audience/ecommerce/quotes
    And the request header x-subject is 'ada' for 4th ordered request
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    And a 5th ordered POST request to /var-audience/ecommerce/quotes
    And the request header x-subject is 'bob' for 5th ordered request
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    And a 6th ordered POST request to /var-audience/ecommerce/quotes
    And a request payload using an application/json empty content template for 6th ordered request
    And the request payload properties for 6th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    And a 7th ordered GET request to /_admin/apps/var-audience/structure
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    Then the 3rd ordered response status code is 200
    And the response payload properties for 3rd ordered response are:
      | components['ecommerce/sale']      | active |
      | components['ecommerce/sale~next'] | active |
    And the response payload properties for 4th ordered response are:
      | discounts[0].by     | ecommerce/sale~next |
      | discounts[0].amount | 2500                |
      | discounts[1]        | undefined           |
      | total               | 7500                |
    And the response payload properties for 5th ordered response are:
      | discounts[0].by | ecommerce/sale |
      | discounts[1]    | undefined      |
      | total           | 9000           |
    And the response payload properties for 6th ordered response are:
      | discounts[0].by | ecommerce/sale |
      | total           | 9000           |
    And the response payload properties for 7th ordered response are:
      | quiet                                                            | true            |
      | summary.components                                               | 11              |
      | summary.registrations                                            | 4               |
      | structure.components['ecommerce/sale~next'].artifact             | promotion@1.0.0 |
      | structure.components['ecommerce/sale~next'].audience.subjects[0] | ada             |
      | structure.components['ecommerce/sale'].audience                  | undefined       |

  Scenario: A share of shoppers gets the variant and raising the share keeps those who had it
    Given a PUT request to /_admin/apps/var-share/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/var-share/scopes/ecommerce/components
    And a request payload using an application/json sale.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/var-share/scopes/ecommerce/components/sale/variants/next
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact          | promotion@1.0.0 |
      | config.label      | Sale, bigger    |
      | config.percentOff | 25              |
      | audience.percent  | 20              |
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /_admin/apps/var-share/assignment?subject=shopper-4
    And the 4th ordered request is executed
    And a 5th ordered GET request to /_admin/apps/var-share/assignment?subject=shopper-1
    And the 5th ordered request is executed
    And a 6th ordered PUT request to /_admin/apps/var-share/scopes/ecommerce/components/sale/variants/next
    And a request payload using an application/json empty content template for 6th ordered request
    And the request payload properties for 6th ordered request are:
      | artifact          | promotion@1.0.0 |
      | config.label      | Sale, bigger    |
      | config.percentOff | 25              |
      | audience.percent  | 60              |
    And a 7th ordered GET request to /_admin/apps/var-share/assignment?subject=shopper-4
    And a 8th ordered GET request to /_admin/apps/var-share/assignment?subject=shopper-1
    And a 9th ordered GET request to /_admin/apps/var-share/assignment?subject=shopper-2
    And a 10th ordered POST request to /var-share/ecommerce/quotes
    And the request header x-subject is 'shopper-1' for 10th ordered request
    And a request payload using an application/json empty content template for 10th ordered request
    And the request payload properties for 10th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    And a 11th ordered POST request to /var-share/ecommerce/quotes
    And the request header x-subject is 'shopper-1' for 11th ordered request
    And a request payload using an application/json empty content template for 11th ordered request
    And the request payload properties for 11th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    When the 6th ordered request is executed
    And the 7th ordered request is executed
    And the 8th ordered request is executed
    And the 9th ordered request is executed
    And the 10th ordered request is executed
    And the 11th ordered request is executed
    Then the response payload property components['ecommerce/sale'].arm is 'ecommerce/sale~next' for 4th ordered response
    And the response payload property components['ecommerce/sale'].arm is 'ecommerce/sale' for 5th ordered response
    And the 6th ordered response status code is 200
    And the response payload property components['ecommerce/sale'].arm is 'ecommerce/sale~next' for 7th ordered response
    And the response payload property components['ecommerce/sale'].arm is 'ecommerce/sale~next' for 8th ordered response
    And the response payload property components['ecommerce/sale'].arm is 'ecommerce/sale' for 9th ordered response
    And the response payload properties for 10th ordered response are:
      | discounts[0].by | ecommerce/sale~next |
      | total           | 7500                |
    And the response payload properties for 11th ordered response are:
      | discounts[0].by | ecommerce/sale~next |
      | total           | 7500                |

  Scenario: A request keeps its side through every component it passes
    Given a PUT request to /_admin/apps/var-through/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/var-through/scopes/ecommerce/components
    And a request payload using an application/json sale.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/var-through/scopes/ecommerce/components/sale/variants/next
    And a request payload using an application/json bigger-for-ada.json resource for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /var-through/ecommerce/carts/shared-basket/items
    And the request header x-subject is 'ada' for 4th ordered request
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | sku      | tee |
      | quantity | 4   |
    And a 5th ordered GET request to /var-through/ecommerce/carts/shared-basket
    And the request header x-subject is 'bob' for 5th ordered request
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 4th ordered response status code is 201
    And the response header x-served-by is 'cart@1.0.0' for 4th ordered response
    And the response payload properties for 4th ordered response are:
      | totals.discounts[0].by | ecommerce/sale~next |
      | totals.total           | 7500                |
    And the response payload properties for 5th ordered response are:
      | lines[0].quantity      | 4              |
      | totals.discounts[0].by | ecommerce/sale |
      | totals.total           | 9000           |

  Scenario: Promoting a variant makes it the component for everyone
    Given a PUT request to /_admin/apps/var-promote/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/var-promote/scopes/ecommerce/components
    And a request payload using an application/json sale.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/var-promote/scopes/ecommerce/components/sale/variants/next
    And a request payload using an application/json bigger-for-ada.json resource for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /_admin/apps/var-promote/scopes/ecommerce/components/sale/variants/next/promote
    And a 5th ordered POST request to /var-promote/ecommerce/quotes
    And the request header x-subject is 'bob' for 5th ordered request
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    And a 6th ordered GET request to /_admin/apps/var-promote/scopes/ecommerce/components/sale
    And a 7th ordered GET request to /_admin/apps/var-promote/assignment?subject=ada
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    Then the 4th ordered response status code is 200
    And the response payload properties for 4th ordered response are:
      | components['ecommerce/sale']      | active    |
      | components['ecommerce/sale~next'] | undefined |
    And the response payload properties for 5th ordered response are:
      | discounts[0].by | ecommerce/sale |
      | discounts[1]    | undefined      |
      | total           | 7500           |
    And the response payload properties for 6th ordered response are:
      | status            | active       |
      | config.label      | Sale, bigger |
      | audience          | undefined    |
      | registrationCount | 1            |
    And the response payload property components['ecommerce/sale'] is undefined for 7th ordered response

  Scenario: Removing a variant puts everyone back on the component
    Given a PUT request to /_admin/apps/var-remove/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/var-remove/scopes/ecommerce/components
    And a request payload using an application/json sale.json resource for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/var-remove/scopes/ecommerce/components/sale/variants/next
    And a request payload using an application/json bigger-for-ada.json resource for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered DELETE request to /_admin/apps/var-remove/scopes/ecommerce/components/sale/variants/next
    And a 5th ordered POST request to /var-remove/ecommerce/quotes
    And the request header x-subject is 'ada' for 5th ordered request
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload properties for 5th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    And a 6th ordered GET request to /_admin/apps/var-remove/structure
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    Then the 4th ordered response status code is 200
    And the response payload properties for 4th ordered response are:
      | components['ecommerce/sale']      | active    |
      | components['ecommerce/sale~next'] | undefined |
    And the response payload properties for 5th ordered response are:
      | discounts[0].by | ecommerce/sale |
      | discounts[1]    | undefined      |
      | total           | 9000           |
    And the response payload properties for 6th ordered response are:
      | quiet                 | true |
      | summary.components    | 10   |
      | summary.registrations | 3    |

  Scenario: A component offered to an audience is offered to nobody else
    Given a PUT request to /_admin/apps/var-flag/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/var-flag/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact          | promotion@1.0.0 |
      | name              | preview         |
      | config.label      | Preview         |
      | config.percentOff | 15              |
      | audience.subjects | ["ada"]         |
    And a 3rd ordered POST request to /var-flag/ecommerce/quotes
    And the request header x-subject is 'ada' for 3rd ordered request
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    And a 4th ordered POST request to /var-flag/ecommerce/quotes
    And the request header x-subject is 'bob' for 4th ordered request
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | lines | [{"sku":"tee","quantity":4}] |
    And a 5th ordered GET request to /_admin/apps/var-flag/assignment?subject=bob
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    And the 4th ordered request is executed
    And the 5th ordered request is executed
    Then the 2nd ordered response status code is 201
    And the response payload property components['ecommerce/preview'] is 'active' for 2nd ordered response
    And the response payload properties for 3rd ordered response are:
      | discounts[0].by | ecommerce/preview |
      | total           | 8500              |
    And the response payload properties for 4th ordered response are:
      | discounts[0] | undefined |
      | total        | 10000     |
    And the response payload properties for 5th ordered response are:
      | components['ecommerce/preview'].arm     | ecommerce/preview |
      | components['ecommerce/preview'].offered | false             |

  Scenario: Two versions work on the same stored data
    Given a PUT request to /_admin/apps/var-data/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/var-data/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property artifact is 'wishlist@1.0.0' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/var-data/scopes/ecommerce/components/wishlist/variants/next
    And a request payload using an application/json sharing-for-ada.json resource for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /var-data/ecommerce/wishlists/family/items
    And the request header x-subject is 'bob' for 4th ordered request
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload property sku is 'tee' for 4th ordered request
    And a 5th ordered POST request to /var-data/ecommerce/wishlists/family/items
    And the request header x-subject is 'ada' for 5th ordered request
    And a request payload using an application/json empty content template for 5th ordered request
    And the request payload property sku is 'mug' for 5th ordered request
    And a 6th ordered GET request to /var-data/ecommerce/wishlists/family
    And the request header x-subject is 'bob' for 6th ordered request
    And a 7th ordered POST request to /var-data/ecommerce/wishlists/family/items
    And the request header x-subject is 'bob' for 7th ordered request
    And a request payload using an application/json empty content template for 7th ordered request
    And the request payload property sku is 'bottle' for 7th ordered request
    And a 8th ordered GET request to /var-data/ecommerce/wishlists/family
    And the request header x-subject is 'ada' for 8th ordered request
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    And the 8th ordered request is executed
    Then the response header x-served-by is 'wishlist@1.0.0' for 4th ordered response
    And the response header x-variant is missing for 4th ordered response
    And the response header x-served-by is 'wishlist@1.1.0' for 5th ordered response
    And the response header x-variant is 'next' for 5th ordered response
    And the response payload properties for 5th ordered response are:
      | items[0].sku | tee |
      | items[1].sku | mug |
      | count        | 2   |
    And the response header x-served-by is 'wishlist@1.0.0' for 6th ordered response
    And the response payload properties for 6th ordered response are:
      | items[0].sku | tee       |
      | items[1].sku | mug       |
      | count        | undefined |
    And the 7th ordered response status code is 201
    And the response header x-served-by is 'wishlist@1.1.0' for 8th ordered response
    And the response payload properties for 8th ordered response are:
      | items[2].sku | bottle |
      | count        | 3      |

  Scenario: A route marked as an offer is reachable only by the audience it is offered to
    Given a PUT request to /_admin/apps/var-route/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/var-route/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property artifact is 'wishlist@1.0.0' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/var-route/scopes/ecommerce/components/wishlist/variants/next
    And a request payload using an application/json sharing-for-ada.json resource for 3rd ordered request
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /var-route/ecommerce/wishlists/birthday/share
    And the request header x-subject is 'ada' for 4th ordered request
    And a 5th ordered POST request to /var-route/ecommerce/wishlists/birthday/share
    And the request header x-subject is 'bob' for 5th ordered request
    And a 6th ordered POST request to /var-route/ecommerce/wishlists/birthday/share
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    Then the 4th ordered response status code is 200
    And the response payload property shared is 'true' for 4th ordered response
    And the 5th ordered response status code is 404
    And the response payload property error.code is 'NO_ROUTE' for 5th ordered response
    And the 6th ordered response status code is 404

  Scenario: A component that other components plug into cannot be split
    Given a PUT request to /_admin/apps/var-refuse/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered PUT request to /_admin/apps/var-refuse/scopes/ecommerce/components/pricing/variants/next
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | artifact         | pricing@1.0.0 |
      | audience.percent | 10            |
    And a 3rd ordered GET request to /_admin/apps/var-refuse/structure
    When the 2nd ordered request is executed
    And the 3rd ordered request is executed
    Then the 2nd ordered response status code is 409
    And the response payload properties for 2nd ordered response are:
      | error.code    | UNSPLITTABLE                                                                                                                                                            |
      | error.message | pricing@1.0.0 provides capability "pricing", which other components plug into; a component that provides a capability cannot be offered to an audience or have variants |
    And the response payload properties for 3rd ordered response are:
      | quiet              | true |
      | summary.components | 9    |
      | summary.active     | 9    |

  Scenario: Versions that cannot read each other's data cannot run side by side
    Given a PUT request to /_admin/apps/var-schema/composition
    And a request payload using an application/json ../examples/omnichannel/compositions/online-store.json resource
    And the request is executed
    And a 2nd ordered POST request to /_admin/apps/var-schema/scopes/ecommerce/components
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload property artifact is 'wishlist@1.0.0' for 2nd ordered request
    And the 2nd ordered request is executed
    And a 3rd ordered PUT request to /_admin/apps/var-schema/scopes/ecommerce/components/wishlist/variants/next
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | artifact         | wishlist@2.0.0 |
      | audience.percent | 10             |
    And a 4th ordered GET request to /_admin/apps/var-schema/scopes/ecommerce/components/wishlist~next
    When the 3rd ordered request is executed
    And the 4th ordered request is executed
    Then the 3rd ordered response status code is 409
    And the response payload properties for 3rd ordered response are:
      | error.code    | UNSPLITTABLE                                                                                                                                                                                |
      | error.message | wishlist@2.0.0 stores entity kind "wishlist" at schema 2, which wishlist@1.0.0 does not declare it can read; as variants of "ecommerce/wishlist" both would be working on the same entities |
    And the 4th ordered response status code is 404

  Scenario: Store pickup offered to some shoppers is offered to nobody else
    Given a PUT request to /_admin/apps/var-pickup/composition
    And a request payload using an application/json pickup-for-some.json resource
    And the request is executed
    And a 2nd ordered POST request to /var-pickup/store-001/inventory/tee/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /var-pickup/ecommerce/carts/basket/items
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku      | tee |
      | quantity | 2   |
    And the 3rd ordered request is executed
    And a 4th ordered GET request to /var-pickup/ecommerce/checkout/basket/options
    And the request header x-subject is 'ada' for 4th ordered request
    And a 5th ordered GET request to /var-pickup/ecommerce/checkout/basket/options
    And the request header x-subject is 'bob' for 5th ordered request
    And a 6th ordered POST request to /var-pickup/ecommerce/checkout/basket
    And the request header x-subject is 'bob' for 6th ordered request
    And a request payload using an application/json empty content template for 6th ordered request
    And the request payload properties for 6th ordered request are:
      | reference      | var-pickup-bob   |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
      | customer.email | bob@example.com  |
    And a 7th ordered GET request to /var-pickup/store-001/inventory/tee
    When the 4th ordered request is executed
    And the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    Then the response payload properties for 4th ordered response are:
      | fulfillment[0].method | shipping         |
      | fulfillment[1].method | pickup-store-001 |
    And the response payload properties for 5th ordered response are:
      | fulfillment[0].method | shipping  |
      | fulfillment[1]        | undefined |
    And the response payload property error.message is "This way of getting your order is not offered any more. Please choose another." for 6th ordered response
    And the response payload property reserved is '0' for 7th ordered response

  Scenario: An order placed by someone in the audience is completed by people who are not
    Given a PUT request to /_admin/apps/var-finish/composition
    And a request payload using an application/json pickup-for-some.json resource
    And the request is executed
    And a 2nd ordered POST request to /var-finish/store-001/inventory/tee/receive
    And a request payload using an application/json empty content template for 2nd ordered request
    And the request payload properties for 2nd ordered request are:
      | quantity | 5 |
    And the 2nd ordered request is executed
    And a 3rd ordered POST request to /var-finish/ecommerce/carts/basket/items
    And the request header x-subject is 'ada' for 3rd ordered request
    And a request payload using an application/json empty content template for 3rd ordered request
    And the request payload properties for 3rd ordered request are:
      | sku      | tee |
      | quantity | 2   |
    And the 3rd ordered request is executed
    And a 4th ordered POST request to /var-finish/ecommerce/checkout/basket
    And the request header x-subject is 'ada' for 4th ordered request
    And a request payload using an application/json empty content template for 4th ordered request
    And the request payload properties for 4th ordered request are:
      | reference      | var-finish-ada   |
      | fulfillment    | pickup-store-001 |
      | payment.method | card             |
      | customer.email | ada@example.com  |
    And the 4th ordered request is executed
    And a 5th ordered POST request to /var-finish/store-001/fulfillment/var-finish-ada/ready
    And a 6th ordered POST request to /var-finish/store-001/pickup/confirm
    And the request header x-subject is 'bob' for 6th ordered request
    And a request payload using an application/json empty content template for 6th ordered request
    And the request payload properties for 6th ordered request are:
      | orderId | var-finish-ada |
    And a 7th ordered GET request to /var-finish/ecommerce/orders/var-finish-ada
    And a 8th ordered GET request to /_admin/apps/var-finish/scopes/store-001/components/store-pickup
    When the 5th ordered request is executed
    And the 6th ordered request is executed
    And the 7th ordered request is executed
    And the 8th ordered request is executed
    Then the 4th ordered response status code is 201
    And the response payload property status is 'ready' for 5th ordered response
    And the 6th ordered response status code is 200
    And the response payload properties for 7th ordered response are:
      | status            | picked-up        |
      | history[1].status | ready-for-pickup |
      | history[2].status | picked-up        |
    And the response payload properties for 8th ordered response are:
      | status               | active |
      | audience.subjects[0] | ada    |
      | obligations          | []     |
