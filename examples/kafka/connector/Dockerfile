# Compiles this connector, and puts it into a folder with what of Debezium makes its messages, as Debezium ships it (3.8.0.Final):
#   docker build --output <folder> examples/kafka/connector
# The folder `appd-events` in it is mounted into Kafka's own image. No image comes of this.
#
# Debezium's files come from Maven Central, where what was released stays as it is. (Debezium's own image is made anew every night under the same
# name, and the one of the day before is deleted: whoever named one exactly had it for a day.)
FROM scratch AS debezium
ARG DEBEZIUM=https://repo1.maven.org/maven2/io/debezium
ADD --chmod=644 --checksum=sha256:a2320d76df4a9fcc89409de1d0370ccb6b5c94f1235ebf22cd21360f0ee9277c $DEBEZIUM/debezium-api/3.8.0.Final/debezium-api-3.8.0.Final.jar /
ADD --chmod=644 --checksum=sha256:0c18e43a0d1ed9a9af0dd175c8c37219e475900c63c70205abc3f24156ae6ae2 $DEBEZIUM/debezium-config/3.8.0.Final/debezium-config-3.8.0.Final.jar /
ADD --chmod=644 --checksum=sha256:e2bab9ed517f60f4a7c78c68c16cc1643693e36ebdd30e277e175aaf21414c48 $DEBEZIUM/debezium-connect-plugins/3.8.0.Final/debezium-connect-plugins-3.8.0.Final.jar /
ADD --chmod=644 --checksum=sha256:ce65fae9014eb913e4098b945af548f720bf6643a97f49af8db002a0a81613ab $DEBEZIUM/debezium-connector-common/3.8.0.Final/debezium-connector-common-3.8.0.Final.jar /
ADD --chmod=644 --checksum=sha256:b7ab30bb285a0a6acc0851037fc2b5df432924501bcfa4e17d0467e56e8966f1 $DEBEZIUM/debezium-openlineage-api/3.8.0.Final/debezium-openlineage-api-3.8.0.Final.jar /
ADD --chmod=644 --checksum=sha256:82fc4087842181971a5b219310cbadfd7c0d148d4fa0eb09620b8fb110d609c7 $DEBEZIUM/debezium-storage-api/3.8.0.Final/debezium-storage-api-3.8.0.Final.jar /
ADD --chmod=644 --checksum=sha256:7bc8dc42e2a1c91f40d2df812098773fd2627ac11d9da267cd07da353fc551f2 $DEBEZIUM/debezium-util/3.8.0.Final/debezium-util-3.8.0.Final.jar /

FROM eclipse-temurin:21-jdk@sha256:a23dfdaf46f0fed2a5332565fe504fc02cfe0149ca68f6a58722ab96020cf68d AS made
COPY --from=apache/kafka:4.4.0 /opt/kafka/libs /libs
COPY src /src
RUN mkdir /made /plugin && cd /made \
 && javac --release 21 -Xlint:all,-serial -proc:none -Werror -cp "/libs/*" -d . /src/appd/events/*.java \
 && cp -r /src/META-INF . && jar --create --file /plugin/appd-events.jar appd META-INF

# (In a folder of its own, which everybody may open: on Linux the one that Docker makes is for its owner only, and Kafka runs as somebody else.)
FROM scratch
COPY --from=debezium / /appd-events/
COPY --from=made /plugin /appd-events/
