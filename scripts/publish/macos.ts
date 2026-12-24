// The Mac's half of `bun run publish` (scripts/publish.ts), which makes the
// release: builds Wren.app for its channel, signed with a Developer ID and
// notarised, zips and signs it for Sparkle, makes its delta updates from the
// last few releases (scripts/publish/deltas.ts) and its disk image
// (scripts/dmg.ts), commits and tags the version, and puts them on GitHub
// Releases. The Windows half adds its files to that release afterwards.
//
// Run again after it stops partway through, it resumes: once the tag is made,
// it pushes and releases what it built, in target/publish, without building
// again.
//
// It needs, on this Mac: the Developer ID (WREN_IDENTITY, codesign's name
// for it), a notarytool profile (WREN_NOTARY_PROFILE), Sparkle's private
// key in the login Keychain (account "wren"), `gh` signed in, and what
// scripts/dmg.ts needs.
import { $ } from "bun";
import { isSigned, sign, sparkle } from "../bundle/sparkle";
import { checkDmgTools, dmgOf, makeDmg } from "../dmg";
import { app } from "../shared/platform";
import { type Delta, deltaName, makeDeltas, type Older } from "./deltas";
import {
  buildOf,
  checkNewer,
  fail,
  MANIFESTS,
  OUT,
  publishedReleases,
  REPOSITORY,
  type Release,
  restoreVersion,
  shortVersionOf,
  type Version,
  VERSIONED,
  writeVersion
} from "./release";

// How many releases a delta update is made from. Each is a download of that
// release and a patch to upload, and a copy older than them takes the zip.
const DELTAS = 3;

export async function publishMac(release: Release) {
  const { shortVersion, build, channel, tag, dryRun, branch } = release;
  const identity = process.env.WREN_IDENTITY ?? fail("Set WREN_IDENTITY to the Developer ID's name in codesign.");
  const notaryProfile = process.env.WREN_NOTARY_PROFILE ?? fail("Set WREN_NOTARY_PROFILE to a notarytool profile.");

  // The tag is made only after the zip, its .json and the disk image, so with
  // the tag there, a run stopped after its commit: what is left is to push
  // and release them.
  const resuming = (await $`git rev-parse -q --verify refs/tags/${tag}`.nothrow().quiet()).exitCode === 0;
  const zip = `${OUT}/Wren-${shortVersion}.zip`;
  const json = `${OUT}/Wren-${shortVersion}.json`;
  const dmg = dmgOf(shortVersion);

  /** The delta updates `json` lists, as the files beside it. */
  async function deltaFiles() {
    const { deltas = [] }: { deltas?: Delta[] } = JSON.parse(await Bun.file(json).text());
    return deltas.map(({ from }) => `${OUT}/${deltaName(shortVersion, from)}`);
  }

  if (resuming) {
    if (dryRun) fail(`The tag ${tag} is there already: ${shortVersion} is committed, so there is nothing to try.`);
    const tagged = JSON.parse(await $`git show ${`${tag}:${MANIFESTS[0]}`}`.text());
    if (tagged.version !== shortVersion) fail(`The tag ${tag} is there already, but not on ${shortVersion}'s commit.`);
    const made = await Promise.all([zip, json, dmg].map((path) => Bun.file(path).exists()));
    if (made.includes(false))
      fail(`The tag ${tag} is there already, but ${zip}, ${json} and ${dmg}, which it was made with, are not.`);
    await sparkle();
    const { edSignature } = JSON.parse(await Bun.file(json).text());
    if (!(await isSigned(zip, edSignature))) fail(`${zip} does not match the signature in ${json}.`);
    for (const delta of await deltaFiles())
      if (!(await Bun.file(delta).exists()))
        fail(`The tag ${tag} is there already, but ${delta}, which ${json} lists, is not.`);
    console.log(`The tag ${tag} is there already; resuming with ${zip}.`);
  }

  const out = (await publishedReleases()).map(({ version }) => version);
  checkNewer(release, out);

  if (!resuming) {
    // Now, not once it is notarised, so that trying again costs no submission.
    await checkDmgTools().catch((error) => fail(error.message));
    await make();
    if (dryRun) {
      await restoreVersion();
      console.log(
        `\nDry run: ${zip}, ${json}, its delta updates and ${dmg} are made; nothing is committed, pushed or released.`
      );
      console.log(JSON.stringify(await entry(), null, 2));
      process.exit(0);
    }
    await $`git commit -m ${`chore: release ${shortVersion}`} -- ${VERSIONED}`;
    await $`git tag ${tag}`;
  }
  // Pushing again what is pushed already does nothing.
  await $`git push origin ${branch} ${tag}`;

  // A draft first, with every file, then published, so that the release is
  // never out with a file missing. Stable is GitHub's latest; a beta never
  // is. A resumed run finds its draft, and uploads every file again over what
  // of them is there; once published, the release is left as it is.
  const releases = (await $`gh release list -R ${REPOSITORY} --limit 1000 --json tagName,isDraft`.json()) as {
    tagName: string;
    isDraft: boolean;
  }[];
  const isDraft = releases.find(({ tagName }) => tagName === tag)?.isDraft ?? null;
  if (isDraft === null) {
    const prerelease = channel === "beta" ? ["--prerelease"] : [];
    await $`gh release create ${tag} -R ${REPOSITORY} --draft --verify-tag --generate-notes --title ${`Wren ${shortVersion}`} ${prerelease}`;
  }
  if (isDraft !== false) {
    await $`gh release upload ${tag} -R ${REPOSITORY} --clobber ${zip} ${json} ${dmg} ${await deltaFiles()}`;
    const latest = channel === "stable" ? "--latest" : "--latest=false";
    await $`gh release edit ${tag} -R ${REPOSITORY} --draft=false ${latest}`;
  }

  const url = (await $`gh release view ${tag} -R ${REPOSITORY} --json url --jq .url`.text()).trim();
  console.log(`\nPublished ${url}`);
  console.log(
    `\nTo offer it, add this to the top of \`releases\` in the site's src/app/releases/releases.ts, write its notes, and push. If the entry is there already, add only its \`macos-arm64\`:\n`
  );
  console.log(`${JSON.stringify(await entry(), null, 2)},`);
  console.log(`\nThen publish its Windows half on the Windows laptop: bun run publish --version ${shortVersion}`);

  /**
   * The release's entry in the site's `releases.ts`, with its `macos-arm64`
   * block, from `json` (docs/publishing.md, "The feed"). The file keeps its
   * own fields, as scripts/publish/deltas.ts reads older releases' copies of it.
   */
  async function entry() {
    const {
      version: build,
      edSignature,
      length,
      minimumSystemVersion,
      deltas = []
    } = JSON.parse(await Bun.file(json).text()) as {
      version: string;
      edSignature: string;
      length: number;
      minimumSystemVersion: string;
      deltas?: Delta[];
    };
    return {
      version: shortVersion,
      date: new Date().toISOString().slice(0, 10),
      "macos-arm64": { build, edSignature, length, minimumSystemVersion, ...(deltas.length > 0 && { deltas }) }
    };
  }

  /**
   * The releases a delta update is made from: the `DELTAS` newest that a
   * copy taking this one may be on. Those are the stable ones, and the newest
   * beta while no stable release has followed it, which is where Beta's
   * copies are.
   */
  function olderReleases(): Older[] {
    const older = out
      .map((version: Version) => ({ ...version, build: buildOf(version) }))
      .filter((version) => version.build < build)
      .sort((a, b) => b.build - a.build);
    const beta = older[0]?.beta !== null ? older.slice(0, 1) : [];
    return [...beta, ...older.filter((version) => version.beta === null)]
      .slice(0, DELTAS)
      .map((version) => ({ shortVersion: shortVersionOf(version), build: version.build }));
  }

  /**
   * Writes the version into the manifests and Cargo.toml, and builds,
   * notarises, zips and signs the app into `zip`, with `json`, its delta
   * updates and the disk image `dmg` beside it. If it fails, what it wrote is
   * put back.
   */
  async function make() {
    await sparkle();

    try {
      // Kept only once it is published.
      await writeVersion(release);

      await $`bun run scripts/build.ts --channel ${channel} --identity ${identity}`;
      await $`wren notarize ${app} --keychain-profile ${notaryProfile}`;
      await $`xcrun stapler staple ${app}`;

      await $`rm -rf ${OUT} && mkdir -p ${OUT}`;
      await $`ditto -c -k --keepParent ${app} ${zip}`;
      const { edSignature, length } = await sign(zip);
      const deltas = await makeDeltas(zip, shortVersion, olderReleases(), REPOSITORY, OUT);
      const plist = `${app}/Contents/Info.plist`;
      const minimumSystemVersion = (
        await $`/usr/libexec/PlistBuddy -c "Print :LSMinimumSystemVersion" ${plist}`.text()
      ).trim();
      // What the site writes the feed's item from.
      await Bun.write(
        json,
        JSON.stringify(
          {
            version: String(build),
            shortVersion,
            edSignature,
            length,
            minimumSystemVersion,
            hardwareRequirements: "arm64",
            deltas
          },
          null,
          2
        ) + "\n"
      );
      await makeDmg(app, dmg);
    } catch (error) {
      await restoreVersion();
      throw error;
    }
  }
}
