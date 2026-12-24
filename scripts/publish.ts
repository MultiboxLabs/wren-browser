// Publishes a release, in two halves on two machines, into one GitHub
// release. On the Mac (scripts/publish/macos.ts), it builds, signs and
// notarises Wren.app, makes its Sparkle zip, delta updates and disk image,
// commits and tags the version, and publishes the release. Then on the
// Windows laptop (scripts/publish/windows.ts), the same command builds the
// tag, packs it with Velopack, and adds its installer and packages to that
// release. Nobody is offered it yet: the site's feeds list what is in its
// `releases.ts`, so each half ends by printing what to add there.
//
//   bun run publish --version 1.2.0           a stable release
//   bun run publish --version 1.2.0-beta.1    a beta, a prerelease on GitHub
//   bun run publish --version … --dry-run     all but the commit, the push
//                                             and the upload
//
// Each half says what it needs at its top, and what both share is in
// scripts/publish/release.ts.
import { $ } from "bun";
import { parseArgs } from "util";
import { publishMac } from "./publish/macos";
import { buildOf, fail, parseVersion } from "./publish/release";
import { publishWindows } from "./publish/windows";
import { isMac } from "./shared/platform";

const { values } = parseArgs({
  args: process.argv.slice(2),
  options: { version: { type: "string" }, "dry-run": { type: "boolean", default: false } }
});
const shortVersion = values.version ?? fail("Name the version: --version 1.2.0, or 1.2.0-beta.1 for a beta.");
const version = parseVersion(shortVersion) ?? fail(`"${shortVersion}" is not 1.2.0 or 1.2.0-beta.1.`);
if (version.minor > 99 || version.patch > 99 || (version.beta ?? 0) > 98)
  fail("Minor and patch go up to 99, and betas to 98: the build has two digits for each.");

// What would stop either half, before anything is built.
if ((await $`git status --porcelain`.text()).trim()) fail("Commit or stash what is changed first.");
const branch = (await $`git rev-parse --abbrev-ref HEAD`.text()).trim();
if (branch !== "main" && !branch.startsWith("release/")) fail("Publish from main or a release/ branch.");
if ((await $`gh auth status`.nothrow().quiet()).exitCode !== 0) fail("Sign in with `gh auth login` first.");

const release = {
  shortVersion,
  version,
  build: buildOf(version),
  channel: version.beta === null ? ("stable" as const) : ("beta" as const),
  tag: `v${shortVersion}`,
  dryRun: values["dry-run"],
  branch
};
await (isMac ? publishMac(release) : publishWindows(release));
