// What both halves of `bun run publish` share (scripts/publish.ts): the
// version and its build, the releases out already, and writing the version
// into the manifests. The Mac's half (macos.ts) makes the release and its
// tag, and the Windows half (windows.ts) adds its files to them.
import { $ } from "bun";

export const REPOSITORY = "MultiboxLabs/wren-browser";
export const OUT = "target/publish";
// The manifests a release sets the build of, which Sparkle updates by:
// Stable's and Beta's, which are the same app (Dev's has nothing to update
// to).
const UPDATED = ["wren-app.json", "wren-app.beta.json"];
// The manifests a release sets the version of: Dev's too, so a dev build
// says which release it follows.
export const MANIFESTS = [...UPDATED, "wren-app.dev.json"];
// What a release commits: the manifests, and the crate's version, which
// analytics reports (CARGO_PKG_VERSION), kept the same as theirs.
export const VERSIONED = [...MANIFESTS, "Cargo.toml", "Cargo.lock"];

export type Version = { major: number; minor: number; patch: number; beta: number | null };

/** The release `bun run publish --version` names, and how it runs. */
export type Release = {
  shortVersion: string;
  version: Version;
  build: number;
  channel: "stable" | "beta";
  tag: string;
  dryRun: boolean;
  /** The branch it runs on, main or a release/ one. */
  branch: string;
};

export function parseVersion(text: string): Version | null {
  const match = /^(\d+)\.(\d+)\.(\d+)(?:-beta\.(\d+))?$/.exec(text);
  if (!match) return null;
  const [, major, minor, patch, beta] = match;
  return { major: +major, minor: +minor, patch: +patch, beta: beta === undefined ? null : +beta };
}

export function shortVersionOf({ major, minor, patch, beta }: Version) {
  return `${major}.${minor}.${patch}${beta === null ? "" : `-beta.${beta}`}`;
}

/**
 * The build, which Sparkle compares (CFBundleVersion): the version as one
 * number, so the two always sort alike. A beta comes before its release, as
 * 1.2.0-beta.3 (1020003) before 1.2.0 (1020099), and so a stable hotfix of an
 * older version is never offered to a newer beta.
 */
export function buildOf({ major, minor, patch, beta }: Version) {
  return major * 1_000_000 + minor * 10_000 + patch * 100 + (beta ?? 99);
}

export function fail(message: string): never {
  console.error(message);
  process.exit(1);
}

/** A published release, with the names of its files. */
export type Published = { version: Version; files: string[] };

/** Every release published, drafts left out, with the names of its files. */
export async function publishedReleases(): Promise<Published[]> {
  const lines =
    await $`gh api ${`repos/${REPOSITORY}/releases`} --paginate --jq ${".[] | select(.draft | not) | {tag: .tag_name, files: [.assets[].name]}"}`.text();
  return lines
    .split("\n")
    .filter(Boolean)
    .map((line) => JSON.parse(line) as { tag: string; files: string[] })
    .map(({ tag, files }) => ({ version: parseVersion(tag.replace(/^v/, "")), files }))
    .filter((release): release is Published => release.version !== null);
}

/**
 * Stops unless the release is newer than what is out, itself left aside: a
 * stable release than the last stable one, and a beta than any, as Beta
 * takes both.
 */
export function checkNewer({ shortVersion, build, channel }: Release, out: Version[]) {
  const newest = out
    .filter((version) => buildOf(version) !== build)
    .filter((version) => channel === "beta" || version.beta === null)
    .map(buildOf)
    .reduce((a, b) => Math.max(a, b), 0);
  if (build <= newest) fail(`${shortVersion} is not newer than what ${channel} has out already.`);
}

/**
 * Writes the version into each manifest, the build where Sparkle reads it,
 * and the crate's version into Cargo.toml and Cargo.lock. `restoreVersion`
 * puts them back.
 */
export async function writeVersion({ shortVersion, build }: Release) {
  for (const path of MANIFESTS) {
    const manifest = JSON.parse(await Bun.file(path).text());
    const written = { ...manifest, version: shortVersion, ...(UPDATED.includes(path) && { build: String(build) }) };
    await Bun.write(path, JSON.stringify(written, null, 2) + "\n");
  }
  await $`bunx prettier --write ${MANIFESTS}`.quiet();
  // Cargo.toml's [package], and Cargo.lock, which updating only the
  // workspace's packages changes nothing else of.
  const cargo = await Bun.file("Cargo.toml").text();
  const packageVersion = /(^\[package\]\n(?:(?!\[).*\n)*?version = )"[^"]*"/m;
  if (!packageVersion.test(cargo)) throw new Error("Cargo.toml has no version under [package].");
  await Bun.write("Cargo.toml", cargo.replace(packageVersion, `$1"${shortVersion}"`));
  await $`cargo update --workspace --offline`.quiet();
}

export async function restoreVersion() {
  await $`git checkout -- ${VERSIONED}`;
}
