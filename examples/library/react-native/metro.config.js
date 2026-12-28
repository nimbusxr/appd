const { getDefaultConfig, mergeConfig } = require("@react-native/metro-config"), path = require("node:path");

// appd's own packages are beside this folder, and take from it what they share with it.
const appd = path.resolve(__dirname, "../../..");
module.exports = mergeConfig(getDefaultConfig(__dirname), {
  watchFolders: [path.join(appd, "sdk"), path.join(appd, "starters/react-native"), path.join(appd, "starters/web")],
  resolver: { nodeModulesPaths: [path.join(__dirname, "node_modules")] },
});
