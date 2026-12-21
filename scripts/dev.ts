// Runs the app against Vite's dev server: the pages are still wren://, but
// the app fetches them from the server, so edits show without a rebuild.
// Rerun after changing src/main: Wren.app is bundled again only when its
// inputs have changed.
//
//   --platform macos|windows    draws the pages as they are on that platform;
//                               the app is still this one's
import { $ } from "bun";
import { realpath, stat } from "node:fs/promises";
import { join, resolve } from "node:path";
import { parseArgs } from "util";
import { manifestOf } from "./channel";
import { notices } from "./notices";
import {
  app,
  bundleArgs,
  bundleSentinel,
  cargoArtifact,
  cargoBuildTarget,
  isMac,
  launchApp,
  type ManifestIcon,
  manifestIcon,
  preparePlatformDeps,
  stopApp
} from "./platform";

const manifest = manifestOf("dev");
const artifactPath = cargoArtifact("debug");
const stampPath = "target/dev-bundle.json";

const url = "http://localhost:5173";

/** Each platform `--platform` takes, by the name the pages know it by (src/renderer/utils/platform.ts). */
const pagePlatforms: Record<string, string> = { macos: "mac", windows: "windows" };

const { platform } = parseArgs({ options: { platform: { type: "string" } } }).values;
if (platform !== undefined && !Object.hasOwn(pagePlatforms, platform))
  throw new Error(`--platform takes macos or windows, not "${platform}".`);

/** A file's size and modification time, which change whenever its content does. */
async function statOf(path: string) {
  const { size, mtimeMs } = await Bun.file(path).stat();
  return `${path}:${size}:${mtimeMs}`;
}

/** `statOf` each file at `path`: the file itself, or each one in a folder. */
async function statsOf(path: string) {
  if (!(await stat(path)).isDirectory()) return [await statOf(path)];
  const files = await Array.fromAsync(new Bun.Glob("**/*").scan({ cwd: path, onlyFiles: true }));
  return Promise.all(files.sort().map((file) => statOf(join(path, file))));
}

/**
 * What the bundle was made from: when this is the same as the last bundle's,
 * and the bundle has not been replaced since (by `bun run build`, which makes
 * the same app), bundling again would only make the same app. The manifest
 * names the icon, the resources and the frameworks it copies in.
 */
async function bundleInputs() {
  const {
    icon,
    resources = [],
    frameworks = []
  } = JSON.parse(await Bun.file(manifest).text()) as {
    icon?: ManifestIcon;
    resources?: string[];
    frameworks?: string[];
  };
  const iconPath = manifestIcon(icon);
  return JSON.stringify({
    executable: await statOf(artifactPath),
    manifest: await Bun.file(manifest).text(),
    branding: iconPath ? await statsOf(iconPath) : null,
    resources: await Promise.all(resources.map(statsOf)),
    frameworks: isMac ? await Promise.all(frameworks.map(statsOf)) : [],
    runtime: await realpath(".wren/runtime").catch(() => null),
    wren: (await $`wren --version`.text()).trim(),
    app: await statOf(bundleSentinel(app)).catch(() => null)
  });
}

async function bundleIsCurrent() {
  const stamp = await Bun.file(stampPath)
    .text()
    .catch(() => null);
  return stamp !== null && stamp === (await bundleInputs().catch(() => null));
}

// Vite starts first, so it comes up while the app is built. It is started
// without bunx: on Windows, killing bunx leaves the Vite it started running.
const vite = Bun.spawn([Bun.which("node") ?? process.execPath, "node_modules/vite/bin/vite.js"], {
  stdout: "inherit",
  stderr: "inherit",
  env: { ...process.env, WREN_PAGE_PLATFORM: platform && pagePlatforms[platform] }
});

try {
  await $`wren install --manifest ${manifest}`;
  await preparePlatformDeps();
  await notices();
  await $`WREN_CHANNEL=dev cargo build ${cargoBuildTarget}`;
  // Nothing in the bundle changes with the pages, which are fetched from the
  // server: only with the executable, the manifest, the icon, the resources
  // or the runtime. On macOS, when only the executable or the resources have
  // changed, --incremental keeps the bundle and signs only the app, instead of
  // making it again, which takes seconds.
  if (!(await bundleIsCurrent())) {
    await Bun.file(stampPath)
      .delete()
      .catch(() => {});
    const bundle = bundleArgs({
      artifact: artifactPath,
      manifest,
      output: app,
      incremental: true
    });
    await $`wren ${bundle}`;
    await Bun.write(stampPath, await bundleInputs());
  }
} catch (error) {
  vite.kill();
  throw error;
}

// Ready once it serves the UI's page: the root has no page of its own.
while (
  !(await fetch(`${url}/pages/ui/`).then(
    (response) => response.ok,
    () => false
  ))
) {
  await Bun.sleep(100);
}

const bundle = resolve(app);
let running: Awaited<ReturnType<typeof launchApp>> | undefined;
const stop = async () => {
  await (running ? running.stop() : stopApp(bundle));
  vite.kill();
  process.exit();
};
process.on("SIGINT", stop);

running = await launchApp({
  bundle,
  env: { WREN_DEV_URL: url },
  attachTerminal: true
});

await running.exited;
vite.kill();
