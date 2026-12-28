# What gives the containers of a cloud their distances, and loses its lines (lines.sh, which compose.yaml puts in place). One
# container of it does that for all the others, in the networks they have: a server has none of it.
FROM debian:trixie-slim
RUN apt-get update -qq && apt-get install -y -qq --no-install-recommends iproute2 > /dev/null && rm -rf /var/lib/apt/lists/*
RUN ln -s lines /usr/local/bin/down && ln -s lines /usr/local/bin/up
CMD ["sh", "/usr/local/bin/lines"]
