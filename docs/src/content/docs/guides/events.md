---
title: Telling other systems what happened
description: A component says in one line that something happened, and other systems hear of it in Kafka, each time and in order.
video:
  name: others-hear-of-it
  title: Others hear of it
  shows: 'One line of a component says that a book was lent, and it is saved together with the loan. Ada borrows a book, and the message is in Kafka a moment later. Then Kafka is stopped, and Maya borrows a book all the same. Kafka is started again, and the message about Maya is there too.'
---

A library is seldom alone. When a book comes back, a reminder service wants to know, and so does whoever counts the loans of the month. The component could tell each of them itself. But then a reader at the desk waits for all of them, and if one is down, either nobody can bring back a book or one of them never hears of it.

With appd a component says what happened, in one line, and goes on. It asks nobody and waits for nobody. appd keeps that line in the same step in which the change is finished, so both are there or neither. From there it goes to Kafka, and whoever wants to know reads it there.

In this guide the library of the [tutorial](/tutorials/first-app/) says that a book was lent. You need the server from [Running it on your own servers](/guides/servers/), because what happened is read in its bucket. `appd dev` and `appd serve` have none.

## Say it

```diff lang="rust" title="library/loans/src/lib.rs"
-            created(entity("loan", &book, "lend", json!([to]))?)
+            let loan = entity("loan", &book, "lend", json!([to]))?;
+            event("loan.begun", &book, json!({ "to": to }))?;
+            created(loan)
```

| | |
|---|---|
| `loan.begun` | What happened. The part before the dot says to what: it becomes the name of the topic |
| `&book` | What it is about. Use the same for all that happens to one thing: what has the same key arrives in its order |
| `json!({ "to": to })` | What others may know. They hear this, and nothing else that the component keeps |

If the book is on loan already, `lend` refuses, the `?` ends the request there, and nobody is told anything. The same is true where the request fails later on, in another component.

The line is `appd.Event("loan.begun", book, …)` in Go and `event("loan.begun", book, …)` in Kotlin.

People may be using version 1.0.0, so this one gets a number of its own:

```diff lang="json" title="library/loans/component.json"
-  "version": "1.0.0",
+  "version": "1.1.0",
```

```diff lang="yaml" title="library/library.yaml"
-  loans: 1.0.0
+  loans: 1.1.0
```

## Take it to Kafka

Kafka Connect is the part of Kafka that brings data in from elsewhere. It needs two things that read our bucket and make messages of what they find: a connector that is in appd's repository, and Debezium's outbox router. One image has both:

```sh
docker build -t library-connect ../appd/examples/kafka/connector
```

This is a Kafka for trying it out, with one broker and nothing on a disk. If you have one, use yours:

```yaml title="library/servers/kafka.yaml"
name: library

services:
  kafka:
    image: apache/kafka:4.4.0
    environment:
      KAFKA_NODE_ID: 1
      KAFKA_PROCESS_ROLES: broker,controller
      KAFKA_LISTENERS: PLAINTEXT://:9092,CONTROLLER://:9093
      KAFKA_ADVERTISED_LISTENERS: PLAINTEXT://kafka:9092
      KAFKA_CONTROLLER_LISTENER_NAMES: CONTROLLER
      KAFKA_LISTENER_SECURITY_PROTOCOL_MAP: CONTROLLER:PLAINTEXT,PLAINTEXT:PLAINTEXT
      KAFKA_CONTROLLER_QUORUM_VOTERS: 1@kafka:9093
      KAFKA_OFFSETS_TOPIC_REPLICATION_FACTOR: 1
    healthcheck:
      test: [CMD, nc, -z, localhost, "9092"]
      interval: 2s
      retries: 30

  connect:
    image: library-connect
    command: [/opt/kafka/bin/connect-distributed.sh, /connect.properties]
    configs: [{ source: connect, target: /connect.properties }]
    environment:
      STORE_SECRET: ${STORE_SECRET}
    ports: ["127.0.0.1:8083:8083"]
    healthcheck:
      test: [CMD, wget, -qO, /dev/null, "http://127.0.0.1:8083/connectors"]
      interval: 2s
      retries: 60
    depends_on: { kafka: { condition: service_healthy } }

configs:
  connect:
    content: |
      bootstrap.servers=kafka:9092
      group.id=connect
      plugin.path=/plugins
      key.converter=org.apache.kafka.connect.storage.StringConverter
      value.converter=org.apache.kafka.connect.storage.StringConverter
      config.storage.topic=connect-configs
      offset.storage.topic=connect-offsets
      status.storage.topic=connect-status
      config.storage.replication.factor=1
      offset.storage.replication.factor=1
      status.storage.replication.factor=1
      config.providers=env
      config.providers.env.class=org.apache.kafka.common.config.provider.EnvVarConfigProvider
```

Start it beside the server, and leave the log open. If `appd dev` runs in that terminal, stop it first with Ctrl+C:

```sh stays instead
cd servers
docker compose -f compose.yaml -f kafka.yaml up --wait
docker compose logs --follow
```

```console
…
appd-1-1  | [keeper] … started …
```

In the second terminal, release the new version:

```sh
cd servers
export APPD_KEY=$PWD/operator.json
appd publish ../loans
appd apply ../library.yaml
```

Now tell the connector where the bucket is. `${env:STORE_SECRET}` is read where the connector runs, so that the key is not stored in Kafka. On a real server, give it a key of its own that may only list and read:

```json title="library/servers/events.json"
{
  "connector.class": "appd.events.EventsConnector",
  "bucket.endpoint": "http://store:9000",
  "bucket.name": "appd",
  "bucket.access.key.id": "appd",
  "bucket.secret.access.key": "${env:STORE_SECRET}",
  "transforms": "outbox",
  "transforms.outbox.type": "io.debezium.transforms.outbox.EventRouter",
  "transforms.outbox.route.topic.replacement": "${routedByValue}",
  "transforms.outbox.table.fields.additional.placement": "type:header:type,component:header:component",
  "topic.creation.default.partitions": "3",
  "topic.creation.default.replication.factor": "1"
}
```

```sh
curl -X PUT http://127.0.0.1:8083/connectors/events/config -H 'content-type: application/json' -d @events.json
```

## See it arrive

Somebody borrows a book:

```sh
curl -X POST http://127.0.0.1:8787/library/main/loans -d '{"book": "dune", "to": "Maya"}'
```

A moment later it is in the topic `library.loan`, under the key `dune`:

```sh
docker compose -f compose.yaml -f kafka.yaml exec kafka /opt/kafka/bin/kafka-console-consumer.sh --bootstrap-server kafka:9092 --topic library.loan --from-beginning --max-messages 1 --formatter-property print.key=true --formatter-property print.headers=true
```

```console
id:…,type:loan.begun,component:main/loans	dune	{"to":"Maya"}
```

One connector serves every application that has this bucket. If it should be for some only, name them: `"applications": "library"`.

## What you can rely on

- **Nothing is lost, for 28 hours.** That is how long Kafka, or the connector, may be away. Afterwards appd no longer has the events, and the connector's log says that some are missing.
- **Nobody waits.** The application does not notice whether Kafka is there. The connector asks the bucket and never the application.
- **The same may come twice, with the same `id`.** That happens when Kafka Connect is stopped at the wrong moment. Whoever reads the topic leaves out an `id` they have seen.
- **What was done with no connection is told once.** A desk that was [cut off](/guides/offline/) sends its loans when it is back. appd carries them out then, and tells of them then. The time of the message is when the book was lent.
- **Now and then something comes late.** If a server dies just after somebody was answered, another one finishes the request 15 to 32 seconds later, and only then is it told. Something newer about the same book may be there first. The time of the message is right even then.
- **A sign-in or a new account is told of only if nothing goes wrong.** If a server dies while somebody makes an account, the account may be there and nobody hears of it. That person got no answer. If they try again, it is told after all.

## When not to

- **For what the reader is waiting for.** Whether a deposit was paid has to be known before the book goes out. Ask that system directly, with `outside`.
- **For another component of the same application.** It is asked with `call`, and need not go through Kafka.
- **If your application runs in two regions.** A region that is lost may take something back that Kafka has heard already. That is not solved yet.

## Take it away again

```sh
docker compose -f compose.yaml -f kafka.yaml down --volumes
```
