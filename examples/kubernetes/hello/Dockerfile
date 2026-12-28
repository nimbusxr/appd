# What hello.yaml runs, in three versions:
#
#   for v in 1 2 3; do docker build --build-arg VERSION=$v -t hello:$v examples/kubernetes/hello; done
FROM node:26-alpine
WORKDIR /hello
COPY server.mjs page.html ./
ARG VERSION=1
ENV VERSION=$VERSION
USER node
EXPOSE 8080
CMD ["node", "server.mjs"]
