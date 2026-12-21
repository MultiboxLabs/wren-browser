// The Windows half of `bun run publish` (scripts/publish.ts), run on the
// Windows laptop once the Mac's half has tagged and published the release.
// It checks out the tag, builds the app for its channel (signed if
// WREN_WINDOWS_SIGN_COMMAND is set, platform.ts), packs Setup.exe and the
// full package with vpk (velopack.ts), makes a delta from the release before
// it in each feed, and uploads them to the same GitHub release. Nobody is
// offered it until the release's entry in the site's `releases.ts` has its
// `windows-x64` block, which this prints.
//
// A dry run before the tag is made builds from this checkout with the
// version written in, and puts the manifests back. Run again after it stops
// partway, it uploads what it built in target/publish without building again.
//
// It needs, on the Windows laptop: the .NET 8 SDK (for vpk) and `gh` signed
// in.
import { $ } from "bun";
import { mkdir, rename, rm } from "node:fs/promises";
import { basename, join } from "node:path";
import { makeInstaller } from "../installer";
import { app, windowsSignCommand } from "../platform";
import { vpk } from "../velopack";
import {
  buildOf,
  checkNewer,
  fail,
  MANIFESTS,
  OUT,
  parseVersion,
  publishedVersions,
  REPOSITORY,
  type Release,
  restoreVersion,
  shortVersionOf,
  type Version,
  writeVersion
} from "./release";

/** A package on the release, as the site lists it: hashes as vpk writes them. */
export type Package = { fileName: string; sha1: string; sha256: string; size: number };

/**
 * The release's block in its entry in the site's `releases.ts`, under
 * `windows-x64`, and its file on the release, `Wren-<version>-windows-x64.json`.
 * The site makes Velopack's feeds from it (docs/publishing.md, "The feed").
 */
export type WindowsBuild = {
  setup: string;
  full: Package;
  /** `from` is the version the delta updates. */
  deltas?: (Package & { from: string })[];
};

/** The block's key in the entry, and the middle of each file's name. */
const ARCH = `windows-${process.arch}`;
const nameOf = (shortVersion: string, file: string) => `Wren-${shortVersion}-${ARCH}${file}`;
const jsonOf = (shortVersion: string) => nameOf(shortVersion, ".json");
const fullOf = (shortVersion: string) => nameOf(shortVersion, "-full.nupkg");
const setupOf = (shortVersion: string) => nameOf(shortVersion, "-Setup.exe");
const deltaOf = (shortVersion: string, from: string) => nameOf(shortVersion, `-from-${from}.nupkg`);

/** A published release, with the names of its files. */
export type Published = { version: Version; files: string[] };

/**
 * The releases this one's deltas start from, one for each feed's chain: in
 * Stable's feed, the stable release before it, and in Beta's, the release of
 * any kind before it (docs/publishing.md, "Windows updates"), which is often
 * the same one. Only releases with Windows files count, so a release Windows
 * skipped leaves no gap, and a pulled one counts like any other.
 */
export function deltaBases({ version, channel }: Pick<Release, "version" | "channel">, published: Published[]) {
  const build = buildOf(version);
  const older = published
    .filter(({ version: older, files }) => buildOf(older) < build && files.includes(jsonOf(shortVersionOf(older))))
    .map(({ version }) => version)
    .sort((a, b) => buildOf(b) - buildOf(a));
  const beta = older[0];
  const stable = channel === "stable" ? older.find((older) => older.beta === null) : undefined;
  return [stable, beta].filter((base, i, bases): base is Version => !!base && bases.indexOf(base) === i);
}

export async function publishWindows(release: Release) {
  const { shortVersion, tag, dryRun, branch } = release;
  const json = join(OUT, jsonOf(shortVersion));
  const unsigned = !windowsSignCommand();
  if (unsigned)
    console.warn(
      "WREN_WINDOWS_SIGN_COMMAND is not set, so this release is unsigned, and SmartScreen will warn about its Setup.exe."
    );
  await vpk();

  await $`git fetch origin tag ${tag} --no-tags`.nothrow().quiet();
  const tagged = (await $`git rev-parse -q --verify refs/tags/${tag}`.nothrow().quiet()).exitCode === 0;
  const releases = await publishedReleases();
  const published = releases.find(({ version }) => shortVersionOf(version) === shortVersion);
  if (!tagged && !dryRun) fail(`${tag} is not tagged yet: publish ${shortVersion} on the Mac first.`);
  if (tagged && !dryRun && !published) fail(`${tag} has no published release yet: finish its Mac half first.`);
  if (tagged && JSON.parse(await $`git show ${`${tag}:${MANIFESTS[0]}`}`.text()).version !== shortVersion)
    fail(`The tag ${tag} is not on ${shortVersion}'s commit.`);
  if (!tagged) checkNewer(release, await publishedVersions(tag));
  if (published?.files.includes(jsonOf(shortVersion))) {
    console.log(`${tag} has its Windows files already.`);
    const windows = await $`gh release download ${tag} -R ${REPOSITORY} -p ${jsonOf(shortVersion)} -O -`.json();
    printEntry(shortVersion, windows);
    return;
  }

  // A dry run makes them again, to try what changed since.
  if (!dryRun && (await made(shortVersion, json))) {
    console.log(`Resuming with what ${json} lists.`);
  } else {
    await rm(OUT, { recursive: true, force: true });
    await mkdir(OUT, { recursive: true });
    if (tagged) {
      await $`git checkout --detach ${tag}`;
      try {
        await make(release, releases, json);
      } finally {
        await $`git checkout ${branch}`;
      }
    } else {
      try {
        await writeVersion(release);
        await make(release, releases, json);
      } finally {
        await restoreVersion();
      }
    }
  }

  const windows: WindowsBuild = JSON.parse(await Bun.file(json).text());
  if (dryRun) {
    console.log(`\nDry run: ${OUT} has ${windows.setup}, its packages and ${json}; nothing is uploaded.`);
    printEntry(shortVersion, windows);
    return;
  }
  // The .json last, as it says the Windows half is all there.
  const packages = [windows.full, ...(windows.deltas ?? [])].map(({ fileName }) => fileName);
  for (const file of [windows.setup, ...packages, jsonOf(shortVersion)])
    await $`gh release upload ${tag} -R ${REPOSITORY} --clobber ${join(OUT, file)}`;
  printEntry(shortVersion, windows);
  if (unsigned) console.warn("\nIt went out unsigned, as WREN_WINDOWS_SIGN_COMMAND is not set.");
}

/** Prints the release's block for its entry in the site's `releases.ts`. */
function printEntry(shortVersion: string, windows: WindowsBuild) {
  console.log(
    `\nTo offer it on Windows, add this to the entry for ${shortVersion} in \`releases\` in the site's src/app/releases/releases.ts, and push. With no entry yet, add one with its \`version\` and \`date\`, and this:\n`
  );
  console.log(`${JSON.stringify(ARCH)}: ${JSON.stringify(windows, null, 2)},`);
}

/**
 * Builds and packs the release into OUT, makes its deltas, and writes
 * `json`. The checkout is already the release's, tagged or with its version
 * written.
 */
async function make(release: Release, releases: Published[], json: string) {
  const { shortVersion, channel } = release;
  await $`bun run scripts/build.ts --channel ${channel}`;
  const work = join(OUT, "vpk");
  await makeInstaller(app, work);

  const feed = JSON.parse(await Bun.file(join(work, `releases.${channel}.json`)).text()) as {
    Assets: { Type: string; FileName: string; SHA1: string; SHA256: string; Size: number }[];
  };
  const vpkFull = feed.Assets.find(({ Type }) => Type === "Full");
  if (!vpkFull) throw new Error(`vpk made no full package in ${work}.`);
  const full = join(OUT, fullOf(shortVersion));
  await rename(join(work, vpkFull.FileName), full);
  const [setup] = await Array.fromAsync(new Bun.Glob("*-Setup.exe").scan({ cwd: work }));
  if (!setup) throw new Error(`vpk made no Setup.exe in ${work}.`);
  await rename(join(work, setup), join(OUT, setupOf(shortVersion)));
  await rm(work, { recursive: true, force: true });

  const deltas: WindowsBuild["deltas"] = [];
  for (const from of deltaBases(release, releases)) {
    const base = shortVersionOf(from);
    const path = join(OUT, deltaOf(shortVersion, base));
    await makeDelta(base, full, path);
    deltas.push({ from: base, ...(await packageOf(path)) });
  }
  const windows: WindowsBuild = {
    setup: setupOf(shortVersion),
    // With the hashes vpk wrote in its own feed for it.
    full: { fileName: fullOf(shortVersion), sha1: vpkFull.SHA1, sha256: vpkFull.SHA256, size: vpkFull.Size },
    ...(deltas.length > 0 && { deltas })
  };
  await Bun.write(json, JSON.stringify(windows, null, 2) + "\n");
}

/**
 * Makes the delta from the release `base`'s full package, downloaded and
 * checked against its .json, to `full`, at `path`, and checks it by
 * patching the base with it. A delta that can't be made stops the run:
 * Velopack applies every delta newer than a copy in order, without checking
 * what each starts from, so a feed with a link missing would patch some
 * copies from the wrong release.
 */
export async function makeDelta(base: string, full: string, path: string) {
  const folder = join(OUT, `base-${base}`);
  await rm(folder, { recursive: true, force: true });
  try {
    await $`gh release download ${`v${base}`} -R ${REPOSITORY} --dir ${folder} -p ${fullOf(base)} -p ${jsonOf(base)}`.quiet();
    const baseFull = join(folder, fullOf(base));
    const listed: WindowsBuild = JSON.parse(await Bun.file(join(folder, jsonOf(base))).text());
    if (listed.full.sha256 !== (await packageOf(baseFull)).sha256)
      throw new Error(`${fullOf(base)} does not match the SHA-256 in ${jsonOf(base)}.`);
    await deltaBetween(baseFull, full, path, folder);
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
}

/** Writes the delta from `base` to `full` at `path`, and patches `base` with it in `scratch` to check it. */
export async function deltaBetween(base: string, full: string, path: string, scratch: string) {
  const vpkPath = await vpk();
  await $`${vpkPath} delta generate --base ${base} --new ${full} --output ${path}`.quiet();
  const patched = join(scratch, "patched.nupkg");
  await $`${vpkPath} delta patch --base ${base} --patch ${path} --output ${patched}`.quiet();
  if ((await packageOf(patched)).sha256 !== (await packageOf(full)).sha256)
    throw new Error(`The delta from ${base} does not patch it into ${full}.`);
}

/** The file at `path` as the site lists it, with its hashes as vpk writes them. */
async function packageOf(path: string): Promise<Package> {
  const sha1 = new Bun.CryptoHasher("sha1");
  const sha256 = new Bun.CryptoHasher("sha256");
  for await (const chunk of Bun.file(path).stream()) {
    sha1.update(chunk);
    sha256.update(chunk);
  }
  return {
    fileName: basename(path),
    sha1: sha1.digest("hex").toUpperCase(),
    sha256: sha256.digest("hex").toUpperCase(),
    size: Bun.file(path).size
  };
}

/** Whether OUT holds the release's .json and every file it lists, matching it. */
async function made(shortVersion: string, json: string) {
  if (!(await Bun.file(json).exists())) return false;
  const { setup, full, deltas = [] }: WindowsBuild = JSON.parse(await Bun.file(json).text());
  if (full.fileName !== fullOf(shortVersion) || !(await Bun.file(join(OUT, setup)).exists())) return false;
  for (const { fileName, sha256 } of [full, ...deltas]) {
    const path = join(OUT, fileName);
    if (!(await Bun.file(path).exists()) || (await packageOf(path)).sha256 !== sha256) return false;
  }
  return true;
}

/** Every published release, with the names of its files. */
async function publishedReleases(): Promise<Published[]> {
  const lines =
    await $`gh api ${`repos/${REPOSITORY}/releases`} --paginate --jq ${".[] | select(.draft | not) | {tag: .tag_name, files: [.assets[].name]}"}`.text();
  return lines
    .split("\n")
    .filter(Boolean)
    .map((line) => JSON.parse(line) as { tag: string; files: string[] })
    .map(({ tag, files }) => ({ version: parseVersion(tag.replace(/^v/, "")), files }))
    .filter((release): release is Published => release.version !== null);
}
