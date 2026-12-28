# demo: [card 1.7s solid]
# demo: [card 3s solid] A region is lost
@docs @store
Feature: A region is lost, as a video
  A shop runs in two regions. Ada orders a backpack, and while the payment provider charges her card, everything in the east loses its power. The west
  goes on with the order where the east left off, and the provider charges her once.

  Scenario: Everything in one region is lost while a card is charged
    # demo: [cut]
    Given the shop web app with the following properties:
      | url                                                | ${sys:host.url}/hartwell/ecommerce |
      | viewport                                           | 1180x700                           |
      | color scheme                                       | light                              |
      | local storage.appd:hartwell/ecommerce/shop:session | key-ada-5d0c81f3                   |
    And the bank web app with the following properties:
      | url          | ${sys:provider.url} |
      | viewport     | 1180x330            |
      | color scheme | light               |
    And the router service with the following properties:
      | url | ${sys:host.url}/hartwell |
    And the docker command with the following properties:
      | command                  | docker |
      | dir                      | cloud  |
      | env.COMPOSE_PROJECT_NAME | store  |
      | timeout                  | 3m     |
    And the appd command with the following properties:
      | command | appd |
      | dir     | ..   |
      | timeout | 3m   |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the payments folder with the following properties:
      | path | ../examples/omnichannel/components/payments |
    And the appd command is run with "apply acceptance/compositions/hartwell.yaml"
    And the appd command's exit code is 0
    And a PUT request to /ecommerce/inventory/online/backpack on router
    And a request payload using an application/json empty content template for request on router
    And the request payload properties for request on router are:
      | onHand | 10 |
    And the request is executed on router
    And the docker command is run with 'compose ps -a --format "{{.Service}} {{.State}}"'
    And the helper command is run with "until /hartwell/_health headers.x-appd-region=east"
    And the "/shop/product/backpack" page of the shop web app is opened
    And the "Add Everyday Backpack to bag" button is clicked
    And the "Bag (1)" link is clicked
    And the page shows "Your bag"
    And the "/shop/checkout" page of the shop web app is opened
    And the page shows "Place order"

    # demo: [voice 6.7s] [action] [show browser] Here's about the worst moment for a data center to go down: right while it's charging somebody's card.
    Then the page shows "You are charged when you place the order, and not before."

    # demo: [voice 6.1s] So that's when we'll do it. Ada places her order, the provider gets the charge,
    When the "Place order" button is clicked
    # demo: [0.2s]
    And the helper command is run with "until ${sys:provider.url}/books/sk_test_hartwell_e4da3b7f times=1"

    # demo: [voice 3.3s] [show terminal] and we kill every machine in the east.
    And the docker command is run with "compose kill appd-east-a appd-east-b balancer-east-a balancer-east-b follower-east s3-east"
    # demo: [1s]
    Then the docker command's exit code is 0

    # demo: [cut]
    When the docker command is run with 'compose ps -a --format "{{.Service}} {{.State}}"'

    # demo: [voice 8.6s] [action] [show cloud] [8.8s] Normally, this is where it gets scary. Did the charge go through? Is there an order? If we try again, does she pay twice?
    Then within 90s the page shows "Thank you. Your order is placed."

    # demo: [voice 8.8s] [show source] [9s] Here's the line that charges her. There's nothing around it about trying again, and nothing about regions. The payments team never had to write that.
    And the src/lib.rs file in the payments folder contains 'outside("provider", "/payment_intents"'

    # demo: [cut]
    And the helper command is run with "until /hartwell/_health headers.x-appd-region=west"

    # demo: [voice 7.8s] [action] [show cloud] The rest is appd. It had already saved her order in a second place, so the west picks up in the middle of the payment.
    Then the page shows "Thank you. Your order is placed."

    # demo: [voice 6.2s] [show browser] [6.6s] About twenty seconds later, Ada has her order. She never had to press anything twice.
    And the page shows "Thank you. Your order is placed."

    # demo: [cut]
    When the "/dashboard/sk_test_hartwell_e4da3b7f" page of the bank web app is opened
    And the page shows "1 payment"
    And the helper command is run with "until ${sys:provider.url}/books/sk_test_hartwell_e4da3b7f times=1"
    Then the helper command's exit code is 0
    When the page is scrolled to the bottom
    Then the page shows "Asked before under this key"

    # demo: [voice 8.1s] [action] [show browser] [1.4s] And the provider? It did get the charge twice. But appd sent it under the same key both times, so she paid once.
    And the page shows "1 payment"
    And the page shows "Asked before under this key"
