# Kafka Connect with this connector in it, and with what of Debezium makes its messages, as Debezium ships it (debezium/connect 3.8.0.Final).
FROM quay.io/debezium/connect@sha256:8e470cbb09df77f4ddc92427bf0b518c4e521d71fcea5f19a1aee4e910563dc9 AS made
COPY src /tmp/src
# (That image has Java's compiler, though no program of that name, and nothing that makes a jar but Python.)
RUN mkdir /tmp/made /tmp/plugin && cd /tmp/made \
 && java -m jdk.compiler/com.sun.tools.javac.Main -Xlint:all,-serial -proc:none -Werror -cp "$(echo /kafka/libs/*.jar | tr ' ' :)" -d . /tmp/src/appd/events/*.java \
 && cp -r /tmp/src/META-INF . && python3 -m zipfile -c /tmp/plugin/appd-events.jar appd META-INF \
 && cp /kafka/connect/debezium-connector-postgres/debezium-*.jar /tmp/plugin && rm /tmp/plugin/debezium-connector-postgres-*.jar

FROM apache/kafka:4.4.0
COPY --from=made /tmp/plugin /plugins/appd-events
