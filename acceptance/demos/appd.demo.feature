# demo: [card 6.7s] [auto] appd: spatiotemporal composability and durable objects
@ios @cloud @isolated
Feature: appd: spatiotemporal composability and durable objects
  One shopper, Ada, and one sales associate, Maya, over three visits to Hartwell's store on
  Mission Street, on the real system. Each chapter is something people do in a store, and each
  shows one part of how appd, the application daemon on workerd, works.

  Hartwell's application is one file, a composition: which version of which team's component
  runs in which scope (the shop online, one store). Everything runs in the cloud; what a team
  says may be embedded also runs on the store's own devices and on a shopper's phone. Every
  panel in every app comes from a component in it.

  1. Ada orders online and picks up in store. A region dies while her card is charged; the
     provider charges her once. Maya's handheld scans the backpack, Ada's folded phone says it
     is ready, and the handheld scans the code on her phone at the desk.
  2. Ada needs boots and asks the shop's assistant, the AI team's component. It uses the other
     teams' tools as her: it finds the boots and asks the store's stock, and offers her the
     button that calls for assistance, which only she can press. Ada and Maya see each other
     on the store's floor until Maya is with her; the POS on the iPad scans the boots. Ada
     pays by card and keeps the receipt on her phone.
  3. Blackout. The store has no power and no line. The iPad and the handheld reach each other
     and go on selling, card included; both count the same stock. When the power is back, every
     sale reaches the cloud once, and the card is charged once.
  4. Ada returns the boots. The POS scans the receipt on her phone, and the refund goes back to
     her card through the provider.

  It needs a cloud: `axx demo --profile cloud demos/appd.demo.feature`.

  Scenario: Ada and Maya, over three visits to Hartwell Mission Street
    # demo: [cut]
    Given the supervisor service with the following properties:
      | url | ${sys:operator.url}/_admin/apps/hartwell |
    And the router service with the following properties:
      | url | ${sys:host.url}/hartwell |
    And the ipad service with the following properties:
      | url | http://127.0.0.1:8797 |
    And the iphone service with the following properties:
      | url | http://127.0.0.1:8796 |
    And the compositions folder with the following properties:
      | path | ./compositions |
    And the shop web app with the following properties:
      | url                                                | ${sys:host.url}/hartwell/ecommerce |
      | local storage.appd:hartwell/ecommerce/shop:session | key-ada-5d0c81f3                   |
    And the bank web app with the following properties:
      | url | ${sys:provider.url} |
    And the phone ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone Duo                                     |
      | permissions | location, camera                               |
      | location    | 37.7650457, -122.4196000                       |
    And the handheld ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPhone 17                                      |
      | permissions | location, camera                               |
      | location    | 37.7652719, -122.4194750                       |
    And the register ios app with the following properties:
      | app         | ../examples/omnichannel/ios/build/Hartwell.app |
      | device      | iPad mini (A20 Pro)                            |
      | permissions | camera                                         |
    And the appd command with the following properties:
      | command | ../framework/cli/appd |
      | dir     | ..                                       |
      | timeout | 3m                                       |
    And the own-cloud command with the following properties:
      | command | mise exec -- node acceptance/cloud/own.mjs |
      | dir     | ..                                         |
      | timeout | 8m                                         |
    And the machines command with the following properties:
      | command | docker compose -p cloud-hartwell ps -a --format "{{.Service}} {{.State}}" |
    And the helper command with the following properties:
      | command | mise exec -- node acceptance/helper.mjs |
      | dir     | ..                                      |
      | timeout | 3m                                      |
    And the own-cloud command is run with "hartwell"
    And the codes command with the following properties:
      | command | mise exec -- node demos/codes.mjs |
      | dir     | .                                 |
      | timeout | 1m                                |
    And a PUT request to /composition on supervisor
    And a request payload using an application/json compositions/hartwell.json resource for request on supervisor
    And the request header prefer is 'return=minimal' for request on supervisor
    And a 2nd ordered GET request to / on supervisor
    And the request header prefer is 'return=minimal' for 2nd ordered request on supervisor
    And a 3rd ordered GET request to /claims on supervisor
    And a PUT request to /ecommerce/inventory/online/backpack on router
    And a request payload using an application/json empty content template for request on router
    And the request payload properties for request on router are:
      | onHand | 10 |
    And a 2nd ordered POST request to /store-001/inventory/backpack/receive on router
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 2nd ordered request on router
    And a request payload using an application/json empty content template for 2nd ordered request on router
    And the request payload properties for 2nd ordered request on router are:
      | quantity | 6 |
    And a 3rd ordered POST request to /store-001/inventory/boots/receive on router
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request on router
    And a request payload using an application/json empty content template for 3rd ordered request on router
    And the request payload properties for 3rd ordered request on router are:
      | quantity | 2 |
    And a 4th ordered POST request to /store-001/inventory/tee/receive on router
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request on router
    And a request payload using an application/json empty content template for 4th ordered request on router
    And the request payload properties for 4th ordered request on router are:
      | quantity | 5 |
    And a 5th ordered GET request to /ecommerce/orders/HW-13490 on router
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 5th ordered request on router
    And a 6th ordered GET request to /store-001/inventory/sunglasses on router
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 6th ordered request on router
    And a 7th ordered GET request to /store-001/inventory/boots on router
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 7th ordered request on router
    And a 8th ordered POST request to /store-001/inventory/sunglasses/receive on router
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 8th ordered request on router
    And a request payload using an application/json empty content template for 8th ordered request on router
    And the request payload properties for 8th ordered request on router are:
      | quantity | 5 |
    And a 9th ordered GET request to /store-001/floor?sku=boots on router
    And a 10th ordered GET request to /store-001/beacons on router
    And a 11th ordered GET request to /ecommerce/shop?panel=departments-tiles on router
    And the request header authorization is 'Bearer key-ada-5d0c81f3' for 11th ordered request on router
    And a POST request to /_edge/nodes/hartwell-pos/sync on ipad
    And a 2nd ordered POST request to /_edge/nodes/hartwell-pos/link on ipad
    And a request payload using an application/json empty content template for 2nd ordered request on ipad
    And the request payload properties for 2nd ordered request on ipad are:
      | up | false |
    And a 3rd ordered POST request to /_edge/nodes/hartwell-pos/mesh on ipad
    And a 4th ordered GET request to /@hartwell-pos/hartwell/store-001/inventory/sunglasses on ipad
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 4th ordered request on ipad
    And a 5th ordered POST request to /_edge/nodes/hartwell-pos/link on ipad
    And a request payload using an application/json empty content template for 5th ordered request on ipad
    And the request payload properties for 5th ordered request on ipad are:
      | up | true |
    And a POST request to /_edge/nodes/hartwell-handheld/sync on iphone
    And a 2nd ordered POST request to /_edge/nodes/hartwell-handheld/link on iphone
    And a request payload using an application/json empty content template for 2nd ordered request on iphone
    And the request payload properties for 2nd ordered request on iphone are:
      | up | false |
    And a 3rd ordered GET request to /@hartwell-handheld/hartwell/store-001/inventory/sunglasses on iphone
    And the request header authorization is 'Bearer key-maya-70c3e9d2' for 3rd ordered request on iphone
    And a 4th ordered POST request to /_edge/nodes/hartwell-handheld/link on iphone
    And a request payload using an application/json empty content template for 4th ordered request on iphone
    And the request payload properties for 4th ordered request on iphone are:
      | up | true |
    And a 5th ordered GET request to /_edge/nodes/hartwell-handheld on iphone
    # demo: [voice 18.1s] [action] [show source] This is Hartwell. They sell online, and they have a store on Mission Street. And this one file is their whole application. Each entry in it names a component that some team built and released. This first one is the storefront, from the design system team.
    And the hartwell.yaml file in the compositions folder contains "artifact: shell@1.0.0"
    # demo: [voice 17.4s] [show source] The file doesn't say where any of this runs. Everything runs in the cloud, and each team says whether its component can also be embedded, on the store's devices or on a shopper's phone. The file only speaks up to hold one back, like the accounts here.
    And the hartwell.yaml file in the compositions folder contains "embed: false"
    # demo: [voice 11.8s] [show diagram] [as operator] [hold response] [supervisor --> engine] appd is the daemon that reads this file. It works out what can start and in what order, and it runs all of it on workerd, Cloudflare's open-source runtime.
    When the request is executed on supervisor
    # demo: [voice 15.3s] [show api] [pause 2s] Right now, forty-four components are running. Each one is a WebAssembly module in its own sandbox. It has no network and no files of its own, so when it needs something, it asks appd for it by name.
    And the 2nd ordered request is executed on supervisor
    Then the response payload properties for 2nd ordered response on supervisor are:
      | components.active | 44   |
      | settled           | true |
    # demo: [cut]
    And the request is executed on router
    And the 2nd ordered request is executed on router
    And the 3rd ordered request is executed on router
    And the 4th ordered request is executed on router
    And the 8th ordered request is executed on router
    And the "/dashboard/sk_test_hartwell_e4da3b7f" page of the bank web app is opened
    And the machines command is run
    And the helper command is run with "until /hartwell/_health headers.x-appd-region=east"
    And the handheld app's camera sees demos/codes/backpack.png
    And the register app's camera sees demos/codes/boots.png
    And the phone app is opened with the "appd-screen://open?at=${sys:host.url}/hartwell/ecommerce/shop&session=key-ada-5d0c81f3" link
    And the handheld app is opened with the "appd-screen://open?at=${sys:host.url}/hartwell/store-001/handheld&session=key-maya-70c3e9d2&scopes=store-001,ecommerce&node=hartwell-handheld&edge=8796&peers=http://127.0.0.1:8797/_mesh/hartwell-pos" link
    And the register app is opened with the "appd-screen://open?at=${sys:host.url}/hartwell/store-001/register&session=key-maya-70c3e9d2&scopes=store-001,ecommerce&node=hartwell-pos&edge=8797&peers=http://127.0.0.1:8796/_mesh/hartwell-handheld" link
    And the appd command is run with 'enrol hartwell hartwell-handheld --node http://127.0.0.1:8796 --scopes store-001,ecommerce'
    And the appd command is run with 'enrol hartwell hartwell-pos --node http://127.0.0.1:8797 --scopes store-001,ecommerce'
    And the phone app shows "Shop by department"
    And the handheld app shows "Pickup orders"
    And the register app shows "This register is closed."
    # demo: [voice 22.1s] [action] [show browser] [as ada] So how does one file turn into four different apps? It starts with a design system. Hartwell's UX team owns a library of building blocks, things like a list, a button, a price, a map, or a code to scan. They write how each one is drawn twice, once for the web and once for iOS.
    And the "/shop" page of the shop web app is opened
    And the page shows "Shop by department"
    # demo: [voice 24.1s] [show api] [hold response] Every other team builds with those blocks, and never writes screen code. A component just describes its part of the screen: here's a title, here's a list of products, here's a button and what it does. When Ada opens the shop, appd asks every component with a panel there for that description. What you're looking at is one of those panels, as data.
    And the 11th ordered request is executed on router
    And the response payload properties for 11th ordered response on router are:
      | team  | "Catalog"            |
      | title | "Shop by department" |
    # demo: [voice 3.8s] [show browser] The web shop turns those blocks into HTML.
    And the page shows "Shop by department"
    # demo: [voice 14.8s] [show foldable] And her phone draws the exact same blocks in SwiftUI. So when the catalog team ships a feature, they ship it once. It shows up everywhere, it looks like Hartwell, and nobody waits on an App Store release.
    And the phone app shows "Shop by department"
    # demo: [voice 13s] [show phone] [as maya] It's a clean split. The UX team owns how things look and feel, and every other team owns what's on the screen and what it does. Maya's handheld runs that same app.
    And the handheld app shows "Pickup orders"
    # demo: [voice 12.8s] [show tablet] So does the POS on the iPad. Those two belong to the store. The operator enrolled each one, so they're trusted to run the store's own components, and that's going to matter later.
    And the register app shows "This register is closed."
    And the "Open the register" button is tapped in the register app
    And the register app shows "Ready for the next customer"
    # demo: [voice 6.1s] [show browser] [as ada] And because every panel comes from a component, the page can tell you who made each part.
    And the "Show what this is made of" button is clicked
    # demo: [voice 3.9s] [pause 2s] That's the deals team, and that's the catalog team.
    And the page is scrolled to the top
    And the page shows "Deals team"
    And the page shows "Catalog team"
    # demo: [0s]
    And the "Hide what this is made of" button is clicked

    # demo: [cut]
    # demo: [card 4.1s] Ada orders online, and picks it up at the store
    # demo: [voice 5.7s] [action] [show browser] [as ada] Ada wants a backpack. She's going to order it on the web, and pick it up at Mission Street.
    And the "/shop/product/backpack" page of the shop web app is opened
    And the page shows "Everyday Backpack"
    And the "Add Everyday Backpack to bag" button is clicked
    And the "Bag (1)" link is clicked
    And the page shows "Your bag"
    And the "/shop/checkout" page of the shop web app is opened
    # demo: [voice 13.8s] That pickup option doesn't come from checkout. Checkout has no idea how orders get to people. The pickup team's component registered itself with checkout, and checkout just lists whoever's registered.
    And the "Pick up at Hartwell Mission Street Free" option is chosen
    # demo: [voice 16s] [show source] [as operator] She's paying by card, so let's look at how that gets charged. Whoever holds Hartwell's Stripe key can charge and refund on Hartwell's account. And copies of these components run on store iPads, where someone could pull a key right out.
    And the hartwell.yaml file in the compositions folder contains "outside:"
    # demo: [voice 22.8s] [show source] So the payments component never holds the key. It asks appd to call the provider. This file says where the provider is and names the key, and the key itself stays in appd's secrets in the cloud. appd adds it, and sends the charge on. In this demo, the provider is a stand-in that speaks Stripe's API.
    And the hartwell.yaml file in the compositions folder contains "$secret: hartwell/provider-key"
    # demo: [voice 2.5s] [show browser] [as ada] Okay, she places the order.
    And the "Place order" button is clicked
    # demo: [voice 7.6s] [show cloud] [as operator] Now let's be unkind. Hartwell runs in two regions, and the east is the one handling Ada's payment.
    And the helper command's output has the following properties:
      | headers.x-appd-region | east |
    # demo: [voice 5.4s] [show cloud] Just as the provider charges her card, we kill every machine in the east.
    And the helper command is run with "until ${sys:provider.url}/books/sk_test_hartwell_e4da3b7f times=1"
    And the helper command's output has the following properties:
      | times | 1 |
    And the helper command is run with 'happens hartwell "lose east"'
    # demo: [voice 10.2s] [show cloud] Her order is a durable object, basically a small database of its own. Every change to it was saved in two places before appd moved on.
    And within 90s the page shows "Thank you. Your order is placed."
    # demo: [voice 4.4s] [show cloud] [pause 2s] So the west picks up exactly where the east left off.
    And the machines command is run
    And the helper command is run with "until /hartwell/_health headers.x-appd-region=west"
    And the helper command's output has the following properties:
      | headers.x-appd-region | west |
    # demo: [voice 3.7s] [show browser] [as ada] [pause 2s] And on Ada's side, the order simply went through.
    And the page shows "HW-13490"
    # demo: [voice 15.9s] [show browser] [as operator] [pause 2s] [camera zoom browser 1.7x 50% 44%] Here's the provider's own dashboard. When the east died, the charge had already been sent, so the west sent it again, with the same idempotency key. There are two requests under one key, and the second got the first one's answer.
    And the "/dashboard/sk_test_hartwell_e4da3b7f" page of the bank web app is opened
    And the page shows "Asked before under this key: the same answer, nothing done"
    # demo: [voice 2.3s] [show browser] [camera zoom browser 1x 50% 50%] So she was charged once.
    And the page shows "1 payment"
    And the helper command is run with 'happens hartwell "back east"'
    And the helper command is run with "until /hartwell/_health headers.x-appd-region=east --steady 1 --within 120"
    And the helper command's output has the following properties:
      | headers.x-appd-region | east |
    And the phone app is opened with the "appd-screen://open?at=${sys:host.url}/hartwell/ecommerce/shop/order/HW-13490&session=key-ada-5d0c81f3" link
    And the phone app shows "Order HW-13490"

    # demo: [cut]
    # demo: [voice 3.3s] [action] [show foldable] [as ada] Ada folds her phone, and puts it in her pocket.
    And the phone app's phone is folded
    # demo: [voice 8.9s] [show phone] [as maya] Over at the store, Maya's handheld already has the order. That list is the pickup team's panel, showing up on the handheld.
    And the handheld app is opened with the "appd-screen://open?at=${sys:host.url}/hartwell/store-001/handheld&session=key-maya-70c3e9d2&edge=8796" link
    And the handheld app shows "Pickup orders"
    # demo: [voice 4.4s] She opens it, and scans the backpack's barcode with the camera.
    And the "Order HW-13490" button is tapped in the handheld app
    And the handheld app shows "For Ada Lovelace"
    And the "Scan an item" button is tapped in the handheld app
    And the handheld app shows "Everything is picked."
    # demo: [voice 2.2s] Then she marks it ready.
    And the "Ready for pickup" button is tapped in the handheld app
    And the handheld app shows "Ready. Waiting for the customer."
    # demo: [voice 10.2s] [show foldable] [as ada] [pause 2s] Ada's phone has been watching her order this whole time, over a single WebSocket, so the outside screen updates on its own. It's ready for pickup.
    And within 3s the phone app shows "Code HW-13490"
    # demo: [voice 8.4s] At the desk, she opens her phone up. That code is the pickup team's panel again, this time on one of the shop's screens.
    And the phone app's phone is unfolded
    And the "Code HW-13490" element is scrolled into view in the phone app
    And the phone app shows "Show this at the pickup desk at Hartwell Mission Street"
    And the handheld app's camera sees demos/codes/hw-13490.png
    And the handheld app is opened with the "appd-screen://open?at=${sys:host.url}/hartwell/store-001/handheld&session=key-maya-70c3e9d2&edge=8796" link
    # demo: [voice 1.8s] [show phone] [as maya] Maya scans it.
    And the "Scan a customer's pickup code" button is tapped in the handheld app
    And the handheld app shows "No orders waiting"
    # demo: [voice 4.8s] [show foldable] [as ada] [pause 2s] And that's it. Ada's phone already knows the order's been picked up.
    And within 3s the phone app shows "Picked up at Hartwell Mission Street. Enjoy."
    And the 5th ordered request is executed on router
    And the response payload property status is "picked-up" for 5th ordered response on router

    # demo: [cut]
    # demo: [card 7.1s] A few weeks later, Ada asks the shop's assistant, and someone in the store comes to find her
    # demo: [voice 3.2s] [action] [show floor] [as ada] A few weeks later, Ada's back at the store.
    And the phone app is opened with the "appd-screen://open?at=${sys:host.url}/hartwell/ecommerce/shop&session=key-ada-5d0c81f3" link
    And the 9th ordered request is executed on router
    And the response payload property name is "Hartwell Mission Street" for 9th ordered response on router
    And the 10th ordered request is executed on router
    And the response payload property beacons[0].id is "door" for 10th ordered response on router
    And the phone app's phone travels at 1.4 m/s through:
      | 37.7650457 | -122.4196000 |
      | 37.7651226 | -122.4196000 |
    # demo: [voice 15.7s] [show foldable] [pause 2s] As she walks in, her app turns into the store's app. She gets a banner, a map, and what's on the shelves. Nobody switched a mode on. The store's components only answer phones that are inside the store, and now hers is.
    And the phone app shows "In store · Hartwell Mission Street"
    # demo: [voice 3.5s] [show floor] This time, she's after a pair of walking boots.
    And the phone app's phone travels at 1.4 m/s through:
      | 37.7651226 | -122.4196000 |
      | 37.7651498 | -122.4196000 |
      | 37.7651498 | -122.4195659 |
    And the phone app is opened with the "appd-screen://open?at=${sys:host.url}/hartwell/ecommerce/shop/product/boots&session=key-ada-5d0c81f3" link
    And the phone app shows "Fell Walking Boots"
    # demo: [voice 10.6s] [show foldable] [as ada] [pause 2s] She doesn't go looking for them. The shop has its own assistant, so she asks it whether Mission Street has the Fell walking boots, and whether someone can bring a pair over.
    And the "Ask Hartwell" field is scrolled into view in the phone app
    And the "Ask Hartwell" field in the phone app is filled with "Does Mission Street have the Fell walking boots? Can someone bring a pair over?"
    And the "Ask" button is tapped in the phone app
    And the phone app shows "Yes. Hartwell Mission Street has 2 pairs of the Fell Walking Boots. I can ask someone to bring a pair to you."
    # demo: [voice 11.4s] [pause 2s] [camera zoom foldable 2x 58% 49%] It tells her there are two pairs right here, and it shows how it found out. It used the catalog team's tool to find the boots, and the inventory team's tool to count them.
    And the "Start over" button is scrolled into view in the phone app
    And the phone app shows "Inventory team's tool"
    # demo: [0s]
    And the helper command is run with "let-in hartwell/ecommerce/shop --as key-ada-5d0c81f3 --grant grant-film-ada"
    And the ada token with the following properties:
      | key             | ${sys:mcp.key}                               |
      | claim.iss       | ${sys:host.url}/hartwell                     |
      | claim.aud       | ${sys:host.url}/hartwell/ecommerce/_mcp/shop |
      | claim.sub       | acct_7f3a9c2e41b8d605                        |
      | claim.scope     | read act                                     |
      | claim.grant     | grant-film-ada                               |
      | claim.client_id | ${sys:assistant.client}                      |
    # demo: [0s]
    And the shop mcp server with the following properties:
      | url                  | ${sys:host.url}/hartwell/ecommerce/_mcp/shop |
      | header.Authorization | Bearer ${token:ada}                          |
    # demo: [0s]
    And the components folder with the following properties:
      | path | ../examples/omnichannel/components |
    # demo: [voice 14.5s] [camera zoom foldable 1x 50% 50%] [show source] [as operator] That assistant is one more component in Hartwell's file, and it belongs to the AI team. It has no way into the shop of its own. This one line hands it the shop's tools, and those are all it gets.
    And the hartwell.yaml file in the compositions folder contains "tools: [shop.ui]"
    # demo: [voice 18.8s] [show source] And a tool is something a team registers, right next to its panel. This is the inventory team registering the stock count. appd offers that same list over MCP, so an assistant from outside that Ada lets in gets exactly these tools, and no others.
    And the inventory-ui/src/lib.rs file in the components folder contains 'SHOP.tool("store_stock"'
    # demo: [0s]
    And the shop mcp server has the store_stock tool with the following properties:
      | annotations.readOnlyHint | true |
    # demo: [0s]
    And the shop mcp server has the call_for_assistance tool with the following properties:
      | annotations.destructiveHint | true |
    # demo: [voice 12.6s] [show foldable] [as ada] [pause 2s] [camera zoom foldable 2x 58% 49%] Now look at what it didn't do. Calling someone over changes something, and appd doesn't let a component do that for a person. So all the assistant can do is offer Ada the button.
    And the phone app shows "Nothing is done until you press this. It is the Service team's tool."
    # demo: [voice 4.1s] [pause 2s] Ada presses it herself, and the call goes out in her name.
    And the "Yes, call for assistance" button is tapped in the phone app
    And the phone app shows "Done: call for assistance."
    # demo: [voice 3.3s] [camera zoom foldable 1x 50% 50%] [pause 2s] And the call shows up right there on her phone.
    And the "See your call" button is scrolled into view in the phone app
    And the "See your call" button is tapped in the phone app
    And the phone app shows "We have told the staff. Someone will be with you shortly."
    # demo: [voice 4.9s] [show phone] [as maya] Maya's handheld shows the call too, and she taps On my way.
    And the handheld app is opened with the "appd-screen://open?at=${sys:host.url}/hartwell/store-001/handheld&session=key-maya-70c3e9d2&edge=8796" link
    And the "Ada Lovelace · Fell Walking Boots" button is tapped in the handheld app
    And the handheld app shows "Ada Lovelace needs help"
    And the "On my way" button is tapped in the handheld app
    # demo: [voice 12.6s] [pause 2s] [camera zoom phone 2x at 8s] Now they need to find each other. While the call is open, the two phones share where they are, only with each other, and only until it's over. Maya can see exactly where Ada is standing.
    And within 30s the handheld app shows "Finding them"
    And the "I'm with them" button is scrolled into view in the handheld app
    And the handheld app shows "Ada Lovelace can see where you are until you are with them."
    # demo: [voice 9s] [camera zoom phone 1x] [show floor] [as maya] Both positions live in the call itself, which is a durable object, so every screen that's watching it updates the moment either of them moves.
    And the handheld app's phone travels at 1.4 m/s through:
      | 37.7652719 | -122.4194750 |
      | 37.7652719 | -122.4196114 |
      | 37.7651498 | -122.4196114 |
      | 37.7651498 | -122.4195773 |
    # demo: [voice 3.2s] [show foldable] [as ada] [pause 2s] [camera zoom foldable 2x] And Ada can watch Maya coming over to her.
    And the "Map of Hartwell Mission Street" element is scrolled into view in the phone app
    And within 30s the phone app shows "right by you"
    # demo: [voice 2s] [camera zoom foldable 1x] [show phone] [as maya] And they've found each other.
    And the "I'm with them" button is tapped in the handheld app
    And the "Message" field is scrolled into view in the phone app
    And within 30s the phone app shows "Maya Ortiz is with you."
    # demo: [voice 5.2s] [show tablet] [as maya] Maya brings a pair over to the POS, and the iPad's camera reads the box.
    And the "Scan an item" button is tapped in the register app
    And the register app shows "Fell Walking Boots"
    # demo: [voice 2.8s] Ada pays by card at the terminal.
    And the "Card (terminal)" button is tapped in the register app
    And the "Take payment" button is tapped in the register app
    And the register app shows "This shift: 1 sales"
    # demo: [voice 5.4s] [pause 1s] Her receipt is a code on the POS. Ada's phone reads it, and keeps it.
    And the register app shows "Scan with the Hartwell app to keep your receipt"
    And the codes command is run with "receipt http://127.0.0.1:8797/@hartwell-pos/hartwell/store-001/receipts/last/pos-1"
    And the codes command's output contains "receipt of"
    And the phone app's camera sees demos/codes/receipt.png
    And the phone app is opened with the "appd-screen://open?at=${sys:host.url}/hartwell/ecommerce/shop/orders&session=key-ada-5d0c81f3" link
    And the "Keep a receipt" button is tapped in the phone app
    # demo: [voice 5.8s] [show foldable] [as ada] [pause 2s] Now the sale is hers. It's in her orders, with the receipt right on her phone.
    And the phone app shows "Bought in store"

    # demo: [cut]
    # demo: [card 5.1s] A storm cuts the store off from the cloud, and it keeps selling
    # demo: [voice 12.1s] [action] [show where] [as maya] One afternoon, a storm takes out the power. The router goes down, and with it, the store's line to the cloud. But Maya's handheld and the iPad both run on batteries.
    And the request is executed on ipad
    And the request is executed on iphone
    And the 5th ordered request is executed on iphone
    And the response payload properties for 5th ordered response on iphone are:
      | enrolled | true |
    And the 2nd ordered request is executed on ipad
    And the 2nd ordered request is executed on iphone
    And the response payload property link is "down" for 2nd ordered response on ipad
    # demo: [voice 20.9s] [show where] Here's why they keep working. Remember embedding? The teams behind the POS, stock and payments said their components can be embedded on devices the store enrolled. So the iPad already has them, signed by their teams and checked when they arrived. When it can't reach the cloud, it just runs them itself.
    And the register app shows "Offline"
    # demo: [voice 12.5s] [show tablet] [pause 2s] A customer buys sunglasses by card. A terminal with no line does what real terminals do. It keeps the card and charges it later, up to a limit, and the store carries that risk.
    And the "Add Round Sunglasses" button is tapped in the register app
    And the "Card (terminal)" button is tapped in the register app
    And the "Take payment" button is tapped in the register app
    And the register app shows "This shift: 2 sales"
    # demo: [voice 16.4s] [pause 2s] [camera zoom tablet 2.5x 50% 25%] Every sale made offline goes into an outbox, and the banner at the top counts them. The device signs each one, and gives it an id it made up itself. That id is a UUIDv7, so nobody has to hand one out.
    And the register app shows "will be sent when you are back"
    # demo: [voice 3.5s] [camera zoom tablet 1x 50% 50%] Another customer buys a tee, and pays cash.
    And the "Add Everyday Crew Tee" button is tapped in the register app
    And the "Cash" button is tapped in the register app
    And the "Take payment" button is tapped in the register app
    And the register app shows "This shift: 3 sales"
    # demo: [voice 8.3s] [show where] [pause 2s] The two devices can't reach the cloud, but they can still reach each other directly, so they swap their copies of the stock records.
    And the 3rd ordered request is executed on ipad
    And the response payload properties for 3rd ordered response on ipad are:
      | peers[0].problem     | undefined         |
      | peers[0].enrolled    | hartwell-handheld |
      | peers[0].theyRefused | []                |
    And the handheld app's camera sees demos/codes/sunglasses.png
    And the handheld app is opened with the "appd-screen://open?at=${sys:host.url}/hartwell/store-001/handheld&session=key-maya-70c3e9d2&edge=8796" link
    # demo: [voice 6.7s] [show phone] Maya checks the sunglasses on her handheld. It says four, so it counts the pair the iPad just sold.
    And the "Stock" button is tapped in the handheld app
    And the "Check stock" button is tapped in the handheld app
    And the handheld app shows "4 on hand"
    # demo: [voice 14.7s] [show phone] [pause 2s] That's because a stock count here isn't a number that one device overwrites. It's built from what each device added and took away. So two copies always merge to the same answer, in any order, without anyone in charge.
    And the 4th ordered request is executed on ipad
    And the response payload property onHand is '4' for 4th ordered response on ipad
    And the 3rd ordered request is executed on iphone
    And the response payload property onHand is '4' for 3rd ordered response on iphone
    # demo: [voice 17.5s] [show where] [pause 2s] Then the power comes back, and each device sends its outbox. The cloud doesn't just take a device's word for what happened. It runs every request again itself, as the person who made it, under the id it was made with. That way, nothing happens twice.
    And the 5th ordered request is executed on ipad
    And the 4th ordered request is executed on iphone
    And the 6th ordered request is executed on router
    And the response payload property onHand is '4' for 6th ordered response on router
    # demo: [voice 9.9s] [show browser] [as operator] [pause 2s] [camera zoom browser 1.7x 50% 44%] And the stored card has now been charged, once. If it had been declined, it would come back as a claim for someone to sort out, instead of just disappearing.
    And the "/dashboard/sk_test_hartwell_e4da3b7f" page of the bank web app is opened
    And within 60s the page shows "3 payments"
    And the 3rd ordered request is executed on supervisor
    And the response payload property claims[0] is undefined for 3rd ordered response on supervisor
    # demo: [voice 9.1s] [camera zoom browser 1x 50% 50%] [show where] [as maya] That's really the point. The store's offline mode isn't a separate app. It's the same components, just running in a different place.
    And the handheld app shows "4 on hand"

    # demo: [cut]
    # demo: [card 5.2s] The boots don't fit, so she returns them with the receipt on her phone
    # demo: [voice 4.8s] [action] [show foldable] [as ada] The boots don't fit, so Ada brings them back, with the receipt on her phone.
    And the phone app shows "Show this at the POS to bring something back."
    And the register app's camera sees demos/codes/receipt.png
    And the register app is opened with the "appd-screen://open?at=${sys:host.url}/hartwell/store-001/register&session=key-maya-70c3e9d2&edge=8797" link
    # demo: [voice 3.4s] [show tablet] [as maya] Maya opens returns, and scans the receipt.
    And the "Returns" button is tapped in the register app
    And the "Scan the order code" button is tapped in the register app
    # demo: [voice 12.4s] [pause 2s] Returns is a third team's component. It works on the order the POS took, through the orders capability. There's one set of orders, with no copy, and no shared database.
    And the register app shows "Fell Walking Boots"
    And the "Return 1 Fell Walking Boots" button is tapped in the register app
    And the register app shows "Bought 1 · 1 returned"
    # demo: [voice 3.7s] [show browser] [as operator] [pause 2s] [camera zoom browser 1.7x 50% 44%] The refund goes back to her card, through the provider.
    And the "/dashboard/sk_test_hartwell_e4da3b7f" page of the bank web app is opened
    And the page shows "Refunded"
    And the handheld app's camera sees demos/codes/boots.png
    And the handheld app is opened with the "appd-screen://open?at=${sys:host.url}/hartwell/store-001/handheld&session=key-maya-70c3e9d2&edge=8796" link
    # demo: [voice 5.8s] [camera zoom browser 1x 50% 50%] [show phone] [as maya] [pause 2s] And the boots go back on the shelf. Maya's handheld counts two again.
    And the "Stock" button is tapped in the handheld app
    And the "Check stock" button is tapped in the handheld app
    And the handheld app shows "2 on hand"
    And the 7th ordered request is executed on router
    And the response payload property onHand is '2' for 7th ordered response on router
    # demo: [card 12.6s] One file, and teams that never had to wait on each other. A region was lost, and a store went dark, and not one sale was lost or charged twice.
