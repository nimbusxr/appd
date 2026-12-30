Feature: A device looks something up by itself, where the composition says that devices may
  Most of what an application asks outside is asked in the cloud, with a key. Some of it needs none, or one that anybody may
  see: a map, a timetable, a library's catalogue. A composition says of such a system that devices ask it by themselves, and
  then somebody's own phone looks something up there also while it does not reach the cloud. It changes nothing there: for that
  a machine has to be enrolled.

  Background:
    Given the appd service with the following properties:
      | url | ${sys:operator.url} |
    And the edge service with the following properties:
      | url | ${sys:edge.url} |
    # A library's catalogue, which somebody else runs (models/mappings/catalogue.json).
    And the mocked catalogue service with the following properties:
      | url | ${sys:models.url} |

  Scenario: A device that is cut off looks something up by itself, with the key that anybody may see
    Given a POST request to /_admin/apps/calls-device/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                           | roaming-lookout@1.0.0                  |
      | config.outside.catalogue.url       | http://models.localhost:8086/catalogue |
      | config.outside.catalogue.publicKey | anybody-may-see-this                   |
      | config.outside.catalogue.embed.url | http://127.0.0.1:8086/catalogue        |
    And the request is executed
    And a PUT request to /_edge/nodes/calls-device-1 on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url} |
      | app    | calls-device    |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/calls-device-1/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/calls-device-1/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered GET request to /@calls-device-1/calls-device/main/http?system=catalogue&path=/books/near on edge
    When the 4th ordered request is executed on edge
    Then the 4th ordered response status code is 200 on edge
    And the response payload properties for 4th ordered response on edge are:
      | heard.status     | 200  |
      | heard.body.title | Emma |
    And the response header x-appd-offline is '"true"' for 4th ordered response on edge
    And the mocked GET request to path /catalogue/books/near named near was received by catalogue
    And the header authorization for mocked request named near on catalogue is 'Bearer anybody-may-see-this'

  Scenario: A device that is cut off changes nothing outside, and says who would
    Given a POST request to /_admin/apps/calls-device-changes/scopes/main/components
    And a request payload using an application/json empty content template
    And the request payload properties are:
      | artifact                           | roaming-lookout@1.0.0                  |
      | config.outside.catalogue.url       | http://models.localhost:8086/catalogue |
      | config.outside.catalogue.publicKey | anybody-may-see-this                   |
      | config.outside.catalogue.embed.url | http://127.0.0.1:8086/catalogue        |
    And the request is executed
    And a PUT request to /_edge/nodes/calls-device-changes-1 on edge
    And a request payload using an application/json empty content template for request on edge
    And the request payload properties for request on edge are:
      | origin | ${sys:host.url}      |
      | app    | calls-device-changes |
    And the request is executed on edge
    And a 2nd ordered POST request to /_edge/nodes/calls-device-changes-1/sync on edge
    And the 2nd ordered request is executed on edge
    And a 3rd ordered POST request to /_edge/nodes/calls-device-changes-1/link on edge
    And a request payload using an application/json empty content template for 3rd ordered request on edge
    And the request payload properties for 3rd ordered request on edge are:
      | up | false |
    And the 3rd ordered request is executed on edge
    And a 4th ordered POST request to /@calls-device-changes-1/calls-device-changes/main/ask on edge
    And a request payload using an application/json empty content template for 4th ordered request on edge
    And the request payload properties for 4th ordered request on edge are:
      | system     | catalogue            |
      | path       | /books/never-changed |
      | body.title | Emma                 |
    When the 4th ordered request is executed on edge
    Then the 4th ordered response status code is 503 on edge
    And the response payload properties for 4th ordered response on edge are:
      | error.code    | OFFLINE                                                                         |
      | error.message | only the origin, or a machine enrolled to, asks "catalogue" to change something |
    And the mocked POST request to path /catalogue/books/never-changed named never on catalogue was not received
