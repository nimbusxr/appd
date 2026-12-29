Feature: Somebody goes to an address outside for what they pressed, and comes back
  Some things a person can only do somewhere else: pay on a page of whoever takes the money, put their name under a paper, show
  who they are. A component says where a press leads (`visit`). They go there, and when they are back what they pressed is sent, with what
  they came back with. The component hears it, and so decides what comes of it.

  Here it is a bridge with a toll, which is paid at an office that somebody else runs. For each toll the office has another
  address, which only the answer to the press has. A pass is shown at an address that is known, so whoever does that leaves at once.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |

  Scenario: One press asks where to pay, takes them there, and is done when they are back
    Given a PUT request to /_admin/apps/visit-pays/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact      | shell@1.0.0              |
      | scopes.main.components.desk.web           | guests-web@1.0.0         |
      | scopes.main.components.toll.artifact      | toll@1.0.0               |
      | scopes.main.components.toll.config.office | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact   | greeter@1.0.0            |
    And the request is executed
    And a 2nd ordered GET request to /visit-pays/main/crossings/emma
    And the request header authorization is 'Bearer emma' for 2nd ordered request
    And the desk web app with the following properties:
      | url                                             | ${sys:host.url}/visit-pays/main |
      | local storage.appd:visit-pays/main/desk:session | emma                            |
    And the "/desk/bridge" page is opened
    And the "Pay the toll" button is clicked
    And the page shows "Toll 1 is one crown."
    When the "Pay one crown" link is clicked
    And the page shows "You may cross"
    And the page shows "The toll is paid"
    And the 2nd ordered request is executed
    Then the "/desk/bridge" page is shown
    And the response payload properties for 2nd ordered response are:
      | asked     | 1   |
      | said.paid | yes |
      | said.of   | "1" |

  Scenario: What they did not do there is said where they had pressed
    Given a PUT request to /_admin/apps/visit-unpaid/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0              |
      | scopes.main.components.desk.web                | guests-web@1.0.0         |
      | scopes.main.components.toll.artifact           | toll@1.0.0               |
      | scopes.main.components.toll.config.office      | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0            |
      | scopes.main.components.greeter.config.visitors | true                     |
    And the request is executed
    And a 2nd ordered GET request to /visit-unpaid/main/crossings/emma
    And the request header authorization is 'Bearer emma' for 2nd ordered request
    And the desk web app with the following properties:
      | url                                               | ${sys:host.url}/visit-unpaid/main |
      | local storage.appd:visit-unpaid/main/desk:session | emma                              |
    And the "/desk/bridge" page is opened
    And the "Pay the toll" button is clicked
    When the "Do not pay" link is clicked
    And the page shows "The toll was not paid"
    And the 2nd ordered request is executed
    Then the "/desk/bridge" page is shown
    And the page shows "The toll is not paid"
    And the "Pay the toll" button is enabled
    And the response payload properties for 2nd ordered response are:
      | paid | false |

  Scenario: Whoever goes back instead has pressed nothing, and can press again
    Given a PUT request to /_admin/apps/visit-back/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0              |
      | scopes.main.components.desk.web                | guests-web@1.0.0         |
      | scopes.main.components.toll.artifact           | toll@1.0.0               |
      | scopes.main.components.toll.config.office      | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0            |
      | scopes.main.components.greeter.config.visitors | true                     |
    And the request is executed
    And a 2nd ordered GET request to /visit-back/main/crossings/emma
    And the request header authorization is 'Bearer emma' for 2nd ordered request
    And the desk web app with the following properties:
      | url                                             | ${sys:host.url}/visit-back/main |
      | local storage.appd:visit-back/main/desk:session | emma                            |
    And the "/desk/bridge" page is opened
    And the "Pay the toll" button is clicked
    And the page shows "Toll 1 is one crown."
    And the browser's back button is clicked
    And the page shows "The toll is not paid"
    When the "Pay the toll" button is clicked
    And the page shows "Toll 2 is one crown."
    And the "Pay one crown" link is clicked
    Then the page shows "You may cross"

  Scenario: Where there is nothing to do outside, it is done at once
    Given a PUT request to /_admin/apps/visit-paid/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0              |
      | scopes.main.components.desk.web                | guests-web@1.0.0         |
      | scopes.main.components.toll.artifact           | toll@1.0.0               |
      | scopes.main.components.toll.config.office      | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0            |
      | scopes.main.components.greeter.config.visitors | true                     |
    And the request is executed
    And a 2nd ordered GET request to /visit-paid/main/crossings/emma
    And the request header authorization is 'Bearer emma' for 2nd ordered request
    And the desk web app with the following properties:
      | url                                             | ${sys:host.url}/visit-paid/main |
      | local storage.appd:visit-paid/main/desk:session | emma                            |
    And the "/desk/bridge" page is opened
    And the "Pay the toll" button is clicked
    And the "Pay one crown" link is clicked
    And the page shows "The toll is paid"
    And the page is reloaded
    When the "Pay the toll" button is clicked
    And the page shows "You may cross"
    And the 2nd ordered request is executed
    Then the "/desk/bridge" page is shown
    And the response payload property asked is 2 for 2nd ordered response

  Scenario: To an address that is known they leave at once, and are who they are when they are back
    Given a PUT request to /_admin/apps/visit-pass/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0              |
      | scopes.main.components.desk.web                | guests-web@1.0.0         |
      | scopes.main.components.toll.artifact           | toll@1.0.0               |
      | scopes.main.components.toll.config.office      | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0            |
      | scopes.main.components.greeter.config.visitors | true                     |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/visit-pass/main |
    And the "/desk/bridge" page is opened
    And the page shows "Here is visitor"
    And the "Show a pass" button is clicked
    When the "It is Ada's" link is clicked
    Then the page shows "Welcome across, ada"
    And the "/desk/across/ada" page is shown

  Scenario: An address that somebody was sent makes nobody of them
    What stands behind it counts only for who was led outside from here, in the same tab.
    Given a PUT request to /_admin/apps/visit-link/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0              |
      | scopes.main.components.desk.web                | guests-web@1.0.0         |
      | scopes.main.components.toll.artifact           | toll@1.0.0               |
      | scopes.main.components.toll.config.office      | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0            |
      | scopes.main.components.greeter.config.visitors | true                     |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/visit-link/main |
    When the "/desk?name=ada" page is opened
    And the "/desk/bridge" page is opened
    Then the page shows "Here is visitor"
    And the page does not show "Here is ada"

  Scenario: What is no page is not opened
    Given a PUT request to /_admin/apps/visit-odd/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0              |
      | scopes.main.components.desk.web                | guests-web@1.0.0         |
      | scopes.main.components.toll.artifact           | toll@1.0.0               |
      | scopes.main.components.toll.config.office      | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0            |
      | scopes.main.components.greeter.config.visitors | true                     |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/visit-odd/main |
    And the "/desk/bridge" page is opened
    When the "Pay somewhere odd" button is clicked
    Then the page shows "That could not be done"
    And the page title is "The bridge · desk"

  Scenario: With no connection nobody is led away from what they have
    Given a PUT request to /_admin/apps/visit-offline/composition
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | scopes.main.components.desk.artifact           | shell@1.0.0              |
      | scopes.main.components.desk.web                | guests-web@1.0.0         |
      | scopes.main.components.toll.artifact           | toll@1.0.0               |
      | scopes.main.components.toll.config.office      | ${sys:models.url}/office |
      | scopes.main.components.greeter.artifact        | greeter@1.0.0            |
      | scopes.main.components.greeter.config.visitors | true                     |
    And the request is executed
    And the desk web app with the following properties:
      | url | ${sys:host.url}/visit-offline/main |
    And the "/desk/bridge" page is opened
    And the page shows "The toll is not paid"
    And the browser is offline
    When the "Show a pass" button is clicked
    Then the page shows "Could not connect. Try again."
    And the page shows "The toll is not paid"
    And the "/desk/bridge" page is shown
