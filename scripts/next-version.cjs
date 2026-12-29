#!/usr/bin/env node

const semver = require("semver");
const readline = require("node:readline");

const [bumpType, currentVersion] = process.argv.slice(2);
const allowedBumps = new Set(["patch", "minor", "major"]);

if (!allowedBumps.has(bumpType)) {
  throw new Error(`Unsupported bump type '${bumpType}'. Expected patch, minor, or major.`);
}

const current = semver.parse(currentVersion);
if (!current || current.prerelease.length > 0 || current.build.length > 0) {
  throw new Error(`Cargo.toml has an invalid stable SemVer version: '${currentVersion}'.`);
}

const lines = [];
const input = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });
input.on("line", (line) => lines.push(line));
input.on("close", () => {
  const releases = lines.flatMap((tag) => {
    const version = semver.parse(tag);
    if (!version || version.prerelease.length > 0) return [];
    return [{ tag, version }];
  });

  releases.sort((a, b) => semver.rcompare(a.version, b.version) || a.tag.localeCompare(b.tag));

  let version;
  let previousTag = "";
  if (releases.length === 0) {
    version = current.version;
  } else {
    previousTag = releases[0].tag;
    version = semver.inc(releases[0].version, bumpType);
  }

  if (!version || !semver.valid(version) || semver.prerelease(version)) {
    throw new Error(`Could not calculate a stable SemVer version from '${version}'.`);
  }

  const newTag = `v${version}`;
  if (lines.includes(newTag)) {
    throw new Error(`Release tag '${newTag}' already exists.`);
  }

  process.stdout.write(`version=${version}\nprevious_tag=${previousTag}\n`);
});
