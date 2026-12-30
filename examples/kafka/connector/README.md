# Events of an appd application, in Kafka

A sample beside appd, and no part of it: appd keeps what a component says happened, and has nothing to do with Kafka. This is one way to hand it on.

A component of an application says what happened, in one line (here of a library's loans):

```rust
event("loan.returned", &loan, json!({ "book": book }))?;
```

A moment later it is in Kafka, in the topic for loans, under that loan's key. In between there is one connector for Kafka Connect, and no other program:

1. appd writes the event down in the same step in which the change is over ([ADR 135](../../../docs/adrs/0135-a-component-says-what-happened-and-who-wants-to-know-reads-the-log.md)). Both are there or neither.
2. workerd writes every step into the application's bucket, as it does anyway.
3. The connector reads what is new there, and of that only the table with the events.
4. [Debezium's outbox event router](https://debezium.io/documentation/reference/stable/transformations/outbox-event-router.html) makes the message. It is Debezium's own, as it comes.

The application is asked for nothing and waits for nobody. It does not notice whether Kafka is there.

**What is ours and what is Debezium's.** Debezium reads such logs of many databases, and has nothing for this one. Its connector for SQLite works on the file itself and with triggers in it, and these databases are inside workerd. So what reads the log is ours (`src/`, some 800 lines),
and what a message looks like is Debezium's.

## Start it

You need an instance of appd that has a bucket ([docs/deploying.md](../../../docs/deploying.md)), a Kafka, and Docker, which compiles the connector and puts it into a folder, with Debezium's router beside it:

```sh
docker build --output plugins examples/kafka/connector
```

Mount `plugins/appd-events` into Kafka Connect at `/plugins/appd-events`, with `/plugins` in its `plugin.path`. Kafka's own image will do. Then tell it of the application:

```sh
curl -X PUT http://127.0.0.1:8083/connectors/library-events/config -H 'content-type: application/json' -d '{
  "connector.class": "appd.events.EventsConnector",
  "tasks.max": "1",
  "applications": "library",
  "bucket.endpoint": "https://s3.eu-west-1.amazonaws.com",
  "bucket.name": "library-appd",
  "bucket.region": "eu-west-1",
  "bucket.access.key.id": "…",
  "bucket.secret.access.key": "…",
  "transforms": "outbox",
  "transforms.outbox.type": "io.debezium.transforms.outbox.EventRouter",
  "transforms.outbox.route.topic.replacement": "${routedByValue}",
  "transforms.outbox.table.fields.additional.placement": "type:header:type,component:header:component",
  "key.converter": "org.apache.kafka.connect.storage.StringConverter",
  "value.converter": "org.apache.kafka.connect.storage.StringConverter",
  "topic.creation.default.partitions": "6",
  "topic.creation.default.replication.factor": "3"
}'
```

| Of the event | In the message |
|---|---|
| `loan.returned`, in the application `library` | The topic `library.loan`, and the header `type` with all of `loan.returned` |
| What it is about | The key. So all that happens to one loan is in one partition |
| `json!({ "book": book })` | The value |
| When it happened | The time of the message |
| Which component said it | The header `component` |
| Its id | The header `id` |

| Setting | |
|---|---|
| `applications` | Whose events: the names of applications in appd, with commas between them. All that are in the bucket, unless it is set. One connector for all of them is the least work for the bucket |
| `bucket.endpoint`, `bucket.name`, `bucket.region`, `bucket.access.key.id`, `bucket.secret.access.key` | The bucket that appd has. **Give it a key of its own that may only list and read** |
| `bucket.prefix` | What the names of appd's files begin with: `appd/`, unless it is set |
| `poll.interval.ms` | How often it looks: every 1000 milliseconds, unless it is set |

## What you can rely on

- **Every event of a change that is over arrives.** While Kafka, this connector or the bucket is away, nothing is lost for 28 hours. That is how long appd keeps events. If some are gone before they were read, it says so in its log as an error. (Once, brokers that came back had exchanged their addresses, and Kafka Connect did not find them in two minutes. Starting it again was enough.)
- **An event may come twice, with the same `id`.** That happens where Kafka Connect dies after it handed one on and before it wrote that down. Whoever reads leaves out an `id` that they have seen.
- **The order is not promised.** Two events about one thing may arrive in another order than they happened, whatever their key. The record in the application has the truth. Who needs to know which is newer has the record count its own changes, and says that number in the event ([how](../../../docs/src/content/docs/guides/events.mdx#say-which-is-newer)). A reader leaves out what is older than what it has. The time of the message is when it happened, by the clock of whoever did it.
- **What a device did with no connection** is told once the device is back and the application has carried it out. The time of the message is when it was done there.
- **What it does not understand stops it.** Then the task is `FAILED`, and goes on where it was once it is started again.

## What to know before you use it

- **It is for an application in one place.** Where appd runs in two regions, or with followers, the bucket may have something that is taken back when a region is lost. Then others would have heard of an event which the application knows nothing of.
- **It reads files whose form workerd promises to nobody.** It was made for the workerd in this project's `package.json`. Try it before you take a newer one. An unknown form is never read as something else: it stops.
- **It has a copy of the lists of changes on its disk,** under no name, for as long as it runs. That is more than the events: the answers that people were given are in them too. So whoever may read that disk, or has the key for the bucket, may read those.
- **Each look asks the bucket for one list of names.** Once a second is some 2.6 million questions a month, about $13 at Amazon's prices. Where something is new, it fetches that as well. A list has 1,000 names to a page, and each application some 50 to 100 files. So for 50 applications a look is 3 to 5 questions: about $40 to $65 a month, worked out and not measured. A connector for each of them would ask that much 50 times.

## How it is built

`src/appd/events/` is all of it. It has no library but Kafka Connect's own.

| | |
|---|---|
| `EventsConnector`, `EventsTask` | What Kafka Connect sees: the settings, and the loop that looks and hands on |
| `Changes` | One of the lists of changes, of which every application has sixteen, followed through its files in the bucket |
| `Message` | The form in which workerd writes a piece of its log (Cap'n Proto) |
| `Table` | The rows of one table in a SQLite file |
| `Bucket` | Lists and reads files, with a signature as S3 wants it |
