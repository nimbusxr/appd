# Kafka Connect with this connector in it, and with what of Debezium makes its messages, as Debezium ships it (debezium/connect 3.8.0.Final).
FROM quay.io/debezium/connect:3.8.0.Final@sha256:269e1be6a99f5a76a9e9d8519334c16c3ef03d54128a2ba01f3b65f6d7a280b0 AS made
COPY src /tmp/src
# (That image has Java's compiler, though no program of that name, and nothing that makes a jar but Python.)
RUN mkdir /tmp/made /tmp/plugin && cd /tmp/made \
 && java -m jdk.compiler/com.sun.tools.javac.Main -Xlint:all,-serial -proc:none -Werror -cp "$(echo /kafka/libs/*.jar | tr ' ' :)" -d . /tmp/src/appd/events/*.java \
 && cp -r /tmp/src/META-INF . && python3 -m zipfile -c /tmp/plugin/appd-events.jar appd META-INF \
 && cp /kafka/connect/debezium-connector-postgres/debezium-*.jar /tmp/plugin && rm /tmp/plugin/debezium-connector-postgres-*.jar

# What came of it, a few files: whoever has them already hands them in (`--build-context plugin=<folder>`), and nothing of the above is fetched.
FROM scratch AS plugin
COPY --from=made /tmp/plugin /

FROM apache/kafka:4.4.0
COPY --from=plugin / /plugins/appd-events
