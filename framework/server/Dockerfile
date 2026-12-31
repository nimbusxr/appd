# appd, as it runs on every server (ADR 81): workerd, the cloud's host and an edge server's, and the
# keeper that runs one of the two. Or one of the followers that say they have what a process writes
# before S3 does (framework/relay). What teams write is never in it.
#
# `node framework/cli/image.mjs` puts what goes in beside this file and builds it.
FROM debian:trixie-slim
# workerd needs CA certificates to open a bucket, over plain HTTP too. curl: for looking round from inside.
RUN apt-get update -qq && apt-get install -y -qq --no-install-recommends ca-certificates curl > /dev/null && rm -rf /var/lib/apt/lists/*
# (Whoever builds this may keep their files to themselves, and in here somebody else reads them.)
COPY --chmod=755 workerd /usr/local/bin/workerd
COPY --chmod=755 appd-relay appd-confined appd-tls keeper.sh /usr/local/bin/
COPY --chmod=755 app /app
ARG VERSION=dev
LABEL org.opencontainers.image.source=https://github.com/nimbusxr/appd org.opencontainers.image.licenses=Apache-2.0 org.opencontainers.image.version=$VERSION
ENV APPD_VERSION=$VERSION
# Nobody in particular, and not root: what a process may write is its /state. A volume put there
# for the first time takes its owner from here.
RUN install -d -o 10001 -g 10001 -m 0700 /state
USER 10001:10001
ENTRYPOINT ["sh", "/usr/local/bin/keeper.sh"]
