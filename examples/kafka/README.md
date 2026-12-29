# A console for Kafka

What somebody who looks after Kafka works with: which clusters there are, what their brokers hold, topics, messages, consumer groups, access rules, schemas and connectors; and changing all of that.

```sh
cd examples/kafka
docker compose up -d                                        # three brokers, a Schema Registry and Kafka Connect, filled with made-up data; ready after about a minute. Together 2 GB of memory
../../framework/cli/appd dev compositions/kafka.yaml   # this, brought up to date whenever a file is saved
```

Then open <http://127.0.0.1:8787/kafka/main/console>. `T` shows which parts of a screen other teams have put there. Without a browser, for example:

```sh
K=http://127.0.0.1:8787/kafka/main/clusters
curl $K/local                                               # the cluster
curl $K/local/topics                                        # its topics
curl $K/local/topics/orders.placed/messages                 # the newest messages of one
curl "$K/local/topics/orders.placed/messages?value=customer-005597"   # a search. It looks for a second and says how far it came; "after" goes on from there
curl $K/local/groups/payment-capture                        # a group that does not keep up
curl "$K/local/where?key=order-088004"                       # all messages of one order, in whichever topic, and who has read them
curl $K/local/failed                                        # messages that nobody could handle, one entry for each reason
curl $K/local/schemas                                       # what the Schema Registry has
curl $K/local/connectors                                    # and Kafka Connect: one connector runs, one is paused, one has failed
curl $K/local/attention                                     # what somebody should look at, the worst first
curl -X DELETE $K/local/topics/payments.refunded            # refused, by a rule in compositions/kafka.yaml
curl $K/local/changes                                       # and there is the line about it
```

**A cluster of your own** is a few lines in the composition: where its brokers are and, if it asks who is there, a user, a password (or the name of a secret) and `tls`. How it lets people sign in is found out.
A cluster that takes PLAIN only is told the password itself, and for that the composition needs two lines more, the same for every cluster:

```yaml
says:
  - { size: 4, of: [{ hex: 0011 0001 00000000 ffff }, { size: 2, of: PLAIN }] }
  - { size: 4, of: [{ hex: 0024 0001 00000001 ffff }, { size: 4, of: "\0{user}\0{password}" }] }
```

`compositions/signed-in.yaml` has all of it, for the same three
brokers, which have a second door for whoever signs in:

```sh
../../framework/cli/appd dev compositions/signed-in.yaml --secrets keys/secrets.json --authority keys/authority.pem
```

What is in `keys/` was made for this example alone: the brokers' certificate with its key, an authority that nothing else trusts, and made-up passwords.
Use none of it anywhere else.

No component is told the password ([ADR 121](../../docs/adrs/0121-a-component-signs-in-without-being-told-the-password.md)). What is wrong is said where the cluster is shown: `curl http://127.0.0.1:8787/kafka-signed-in/main/clusters`.

There is no program between this and Kafka. The components speak Kafka's own language, over a connection that appd opens to where the composition says a cluster is
([ADR 115](../../docs/adrs/0115-a-component-may-be-connected-to-a-system-that-does-not-speak-http.md)).

| | |
|---|---|
| `components/cluster` | Speaks with the brokers for all others. Only it can change anything in Kafka, and it refuses to where a cluster is `readOnly`. It asks the Schema Registry and Kafka Connect too, over HTTP (`src/beside.rs`, [ADR 126](../../docs/adrs/0126-a-component-says-how-a-system-outside-is-asked.md)) |
| `components/changes` | Every change comes by here. It asks the rules, writes down what Kafka is going to be asked, has it done, and keeps a line for 400 days: what, on what, who, why, when, who agreed, how it ended. Where a host dies in the middle it is run again and done once. A change that somebody else has to agree to waits here, for seven days at most, and is worked out anew when they do |
| `components/protects` | A rule, which is said in the composition: what may not be done, on what, or what somebody of a certain group has to agree to first, or only a sentence for whoever is about to do it. A rule of another kind is a component that somebody else writes and installs |
| `components/people` | Who people are, and in which groups: a name and a password each, in the composition. A company with a sign-in of its own puts a component of its own in this place. Without one nobody is asked who they are, `by` in a line is empty, and what a second person has to agree to is refused |
| `components/brokers`, `topics`, `groups`, `acls` | What their names say. Each change can be tried first (`"try": true`): the answer says what would happen |
| `components/watch` | Looks at every cluster once a minute and writes down what Kafka does not keep: how fast messages come in and are read, since when a group is behind or stands still, its lag of the last six hours. From that, and from which connectors have failed, it says what somebody should look at |
| `components/messages` | Shows messages, searches, and sends. It has a connection of its own, because a search goes through all of a topic. What was written with a schema of the registry (Avro, Protobuf, JSON Schema) is read by it (`src/written.rs`) |
| `components/failed` | Messages that somebody could not handle, in the topics the composition names: 200 with the same cause are one reason. They are sent back, a few first, with a field corrected if need be, and each once, whoever presses. Of a topic the newest 4,000 messages are looked at, and the answer says so |
| `components/where` | Where is it: every message with one key, in all topics, in the order of their time, and which groups have read it |
| `components/schemas`, `connectors` | The Schema Registry and Kafka Connect of a cluster, where the composition says that it has them. What is secret in a connector's settings is not shown, and is in no line of `changes` |
| `components/clusters-screen`, `topics-screen`, `messages-screen`, `groups-screen` | Which screens there are, what is on them and where each thing leads. Each has the screens of one subject, and a topic's or a group's page is made of what several of them put there. What can be changed is a screen beside its subject: it says what the change would come to, and what the rules say to it, before anybody makes it. `messages-screen` lets others add a column to its list: a team that can say in words what its own messages mean. `clusters-screen` says above every screen which cluster it is of, and leads to the same screen of another |
| `components/attention-screen` | What needs a look, the worst first: groups that stand still, connectors that failed, partitions without a leader. How many there are is said beside the way there, on every screen |
| `components/brokers-screen`, `acls-screen` | The brokers with what each holds and how it is set up; and who may do what, each rule read as a sentence. Before a rule is added it says which topics it is about |
| `components/changes-screen` | What was changed, by whom and why, and what has come of it. What waits for somebody to agree is agreed to or refused here |
| `components/schemas-screen`, `connectors-screen` | The Schema Registry and Kafka Connect. Before a version of a schema is added it is said whether the registry lets it in and what is another way since the last one. A connector is made, set, paused and restarted here, and what is secret in its settings is not shown |
| `components/failed-screen` | What failed, by why: how many nobody has dealt with, what they have in common, and one of them. Before they are sent back it says which groups are given them once more |
| `components/where-screen` | Every message with one key, topic by topic, sorted by time while they are found, and who has not read each of them yet |
| `components/people-screen` | Signing in, and who one is. It goes with `components/people` |
| `components/teams` | The switch that shows what other teams put on a screen, and whom to ask |
| `extensions/` | What three other teams added, without a change to any of the above: `payment-beside` (Payments: a message of theirs in words, in a column of the list and above the message), `label-beside` (Shipping: whether the label of an order was printed, beside any message about it), `order-story` (Support: a screen of its own, what became of an order in the words one uses on the phone, both of the made-up shop and of one that runs on appd, whose [events](connector/README.md) say what happened), `shipping-notes` (Shipping: a note on their topics) |
| `pieces/` | What the screens' components share: how a fact, a column or a note is said |
| `web/` | How it all looks: `said.ts` is what a component may put on a screen, and everything else there draws it. It knows no screen, no address, and no word of Kafka's |
| `protocol/` | Kafka's language: a table of its messages (`messages.rs`), the batches records come in (`records.rs`), and how a connection is begun and somebody signs in (`connection.rs`) |
| [`connector/`](connector/README.md) | A connector for Kafka Connect: what happened in an application of appd, read from its bucket, becomes messages |
| `compose.yaml` | A cluster to look at: 41 topics, groups that keep up, lag, stopped, or are always being shared out anew, and a topic of messages nobody could read. With a Schema Registry (8 subjects) and Kafka Connect (3 connectors) |

**Everything in this Kafka may be changed and deleted**: nothing else goes by it, the scenarios have a small one of their own. To have it as it was in the beginning, run `docker compose down -v && docker compose up -d` here. Until it is back, after about a minute, the console says that the cluster cannot be reached; and its list of changes stays, which appd keeps and not Kafka.

**With no connection** to Kafka its topics and groups are shown as they were seen last, with when that was, and what needed a look then; no message can be read, for they are all in Kafka. A cluster that nobody has reached yet is shown as such (`staging` is one), and the others go on. Where only the registry or Kafka Connect does not answer, only what needs them says so.
Where one broker does not answer, everything else is shown, and `missing` says what is not and why: messages of which partitions, which groups. What was seen before (`attention`, the lag of the last hours) is there all the time, with when that was (`at`).
A broker that is there and says nothing is waited for 8 seconds, once.
Where Kafka did not answer to a change, it is asked again, under the same number, by which a broker knows messages it has already. It forgets that number after a day (`producer.id.expiration.ms`). So after
twenty hours, or twenty-one at most, a change is not asked for again: its line says that nobody knows whether it was done. Where a cluster is set up to forget sooner than that, messages could be there twice.

**Not there yet**: a replay that goes on by itself and can be stopped: one press sends 2,000 failed messages at most. `components/people` and `people-screen` are in none of the compositions yet.
