// SPDX-License-Identifier: Apache-2.0
// The versions of what ships beside appd (the SDKs, the starters): appd's major and minor, then the day and which
// release of that day it is, as one number: 0.1.2026122701. Its first two numbers say which appd it is for; its
// third is a stamp, not a patch to match. The plugin is axx's (github.com/nimbusxr/axx, scripts/release-please).
//
// release-please counts versions. This plugin, registered with it (release.mjs), gives it these
// instead: before release-please plans its release pull request, each component that changed
// gets its stamped version, and when appd moves to another major or minor, so does every
// component, changed or not.
//
// A component may be built from more than its own folder: an app takes appd's edge host from the SDKs, which is built from
// framework/. Of a package release-please knows one folder, and what to leave out of it. So the plugin's "built-from" names the rest, and
// a commit that changes one of these is the component's as well.
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const { ManifestPlugin } = require("release-please/build/src/plugin");
const { buildStrategy } = require("release-please/build/src/factory");
const { parseConventionalCommits } = require("release-please/build/src/commit");
const { registerPlugin } = require("release-please");

/** The plugin's name in release-please-config.json's plugins. */
export const type = "appd-stamp";

/** The day as a number, 20261121, in UTC. */
export function day(now) {
  return now.getUTCFullYear() * 10000 + (now.getUTCMonth() + 1) * 100 + now.getUTCDate();
}

/** Whether a component is released: it changed, it never was, or appd is on another major.minor than its last release. */
export function released(appd, latest, changed) {
  return changed || !latest || latest.major !== appd.major || latest.minor !== appd.minor;
}

/**
 * A component's next version: appd's major and minor, then today and the release's number that
 * day, from 01. A day has 99 at most: the number is two digits of the stamp.
 */
export function stamped(appd, latest, today) {
  const sameLine = latest && latest.major === appd.major && latest.minor === appd.minor;
  const n = sameLine && Math.floor(latest.patch / 100) === today ? (latest.patch % 100) + 1 : 1;
  if (n > 99) {
    throw new Error(`a component has 99 releases a day at most: ${latest.major}.${latest.minor}.${latest.patch} is the 99th`);
  }
  return `${appd.major}.${appd.minor}.${today * 100 + n}`;
}

/**
 * A component's commits and those of appd's since the component's last release that changed what it is built from. Both lists
 * begin with the newest. (appd's has every commit but those that only change what release-please-config.json excludes.)
 */
export function commitsOf(own, appds, builtFrom, lastRelease) {
  const known = new Set(own.map((commit) => commit.sha)), end = appds.findIndex((commit) => lastRelease && commit.sha === lastRelease);
  const touches = (file) => builtFrom.some((from) => file === from || file.startsWith(`${from}/`));
  return [...own, ...(end < 0 ? appds : appds.slice(0, end)).filter((commit) => !known.has(commit.sha) && commit.files?.some(touches))];
}

export class Stamp extends ManifestPlugin {
  /**
   * @param components the components' names (release-please-config.json's "component") that take
   *   appd's major and minor
   * @param builtFrom by a component's name, the files and folders outside its own that it is built from
   * @param now the day's clock, for tests
   */
  constructor(github, targetBranch, repositoryConfig, components, { builtFrom = {}, logger, now = () => new Date() } = {}) {
    super(github, targetBranch, repositoryConfig, logger);
    this.components = new Set(components);
    this.builtFrom = builtFrom;
    this.now = now;
  }

  async preconfigure(strategiesByPath, commitsByPath, releasesByPath) {
    const next = async (path) => {
      const pr = await strategiesByPath[path].buildReleasePullRequest(
        parseConventionalCommits(commitsByPath[path] ?? [], this.logger),
        releasesByPath[path],
      );
      return pr?.version;
    };
    // appd is the root package: the version this release gives it, or the one it has.
    const root = ".";
    if (!strategiesByPath[root]) {
      throw new Error(`the ${type} plugin takes appd's version from the root package ("."), and release-please-config.json has none`);
    }
    const appd = (await next(root)) ?? releasesByPath[root]?.tag.version;
    if (!appd) {
      this.logger.warn(`${type}: appd has no version yet; the components keep release-please's`);
      return strategiesByPath;
    }
    const today = day(this.now());
    const strategies = { ...strategiesByPath };
    for (const path of Object.keys(strategiesByPath)) {
      const component = await strategiesByPath[path].getComponent();
      if (path === root || !component || !this.components.has(component)) {
        continue;
      }
      const latest = releasesByPath[path]?.tag.version;
      commitsByPath[path] = commitsOf(commitsByPath[path] ?? [], commitsByPath[root] ?? [], this.builtFrom[component] ?? [], releasesByPath[path]?.sha);
      const changed = Boolean(await next(path));
      if (!released(appd, latest, changed)) {
        continue;
      }
      const version = stamped(appd, latest, today);
      this.logger.info(`${type}: ${component} is released as ${version} (appd ${appd.major}.${appd.minor}${changed ? "" : ", unchanged"})`);
      strategies[path] = await buildStrategy({
        ...this.repositoryConfig[path],
        github: this.github,
        path,
        targetBranch: this.targetBranch,
        releaseAs: version,
      });
      if (!changed) {
        // Nothing of the component changed: a release needs a line to say why there is one.
        (commitsByPath[path] ??= []).push({
          sha: "",
          message: `chore(${component}): released for appd ${appd.major}.${appd.minor}\n\nRelease-As: ${version}`,
        });
      }
    }
    return strategies;
  }
}

/** Has release-please know the plugin, as release-please-config.json names it. */
export function register(now) {
  registerPlugin(type, ({ github, targetBranch, repositoryConfig, logger, type: said }) =>
    new Stamp(github, targetBranch, repositoryConfig, said.components ?? [], { builtFrom: said["built-from"], logger, now }));
}
