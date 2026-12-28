# What builds workerd for the image that servers run: Bazel brings everything else itself. The source
# and everything built stay in a volume (framework/cli/workerd.mjs), so only what changed is redone.
FROM node:26-trixie
RUN npm install -g @bazel/bazelisk@1.28.1 && mkdir /w && chown node /w
USER node
WORKDIR /w/workerd
