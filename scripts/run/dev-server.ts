// Serves the pages from Vite to a debug build of the app, for `bun run dev`
// and for a screenshot drawn as another platform's (scripts/shots.ts): starts
// Vite, and bundles Wren.app again only when its inputs have changed.
import { $ } from "bun";
import { realpath, stat } from "node:fs/promises";
import { join } from "node:path";
import { notices } from "../bundle/notices";
import {
  bundleArgs,
  cargoArtifact,
  cargoBuildTarget,
  type ManifestIcon,
  manifestIcon,
  preparePlatformDeps
} from "../bundle/wren-bundle";
import { generate } from "../generate";
import { manifestOf } from "../shared/channel";
import { app, bundleSentinel, isMac } from "../shared/platform";

const manifest = manifestOf("dev");
const artifactPath = cargoArtifact("debug");
const stampPath = "target/dev-bundle.json";

const url = "http://localhost:5173";

/** Each platform `--platform` takes, by the name the pages know it by (src/renderer/utils/platform.ts). */
const pagePlatforms: Record<string, string> = { macos: "mac", windows: "windows" };

/** Fails unless `platform` is one the pages can be drawn as, or undefined for this one. */
export function checkPagePlatform(platform: string | undefined) {
  if (platform !== undefined && !Object.hasOwn(pagePlatforms, platform))
    throw new Error(`--platform takes macos or windows, not "${platform}".`);
}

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

/** Bundles the debug build that takes its pages from the server, if it is not as it would be. */
async function bundleDebugApp() {
  await $`wren install --manifest ${manifest}`;
  await preparePlatformDeps();
  await notices();
  await generate(["ipc"]);
  await $`WREN_CHANNEL=dev cargo build ${cargoBuildTarget}`;
  // Nothing in the bundle changes with the pages, which are fetched from the
  // server: only with the executable, the manifest, the icon, the resources
  // or the runtime. On macOS, when only the executable or the resources have
  // changed, --incremental keeps the bundle and signs only the app, instead of
  // making it again, which takes seconds.
  if (await bundleIsCurrent()) return;
  await Bun.file(stampPath)
    .delete()
    .catch(() => {});
  const bundle = bundleArgs({ artifact: artifactPath, manifest, output: app, incremental: true });
  await $`wren ${bundle}`;
  await Bun.write(stampPath, await bundleInputs());
}

/**
 * Starts Vite, with the pages drawn as on `platform`, and has Wren.app ready
 * to take them. Answers the server's address, which the app is told as
 * WREN_DEV_URL, and what stops it.
 */
export async function startDevServer(platform?: string) {
  // Vite starts first, so it comes up while the app is built. It is started
  // without bunx: on Windows, killing bunx leaves the Vite it started running.
  const vite = Bun.spawn([Bun.which("node") ?? process.execPath, "node_modules/vite/bin/vite.js"], {
    stdout: "inherit",
    stderr: "inherit",
    env: { ...process.env, WREN_PAGE_PLATFORM: platform && pagePlatforms[platform] }
  });
  try {
    await bundleDebugApp();
    // Ready once it serves the UI's page: the root has no page of its own.
    while (
      !(await fetch(`${url}/pages/ui/`).then(
        (response) => response.ok,
        () => false
      ))
    ) {
      // One already running on the port keeps this one from starting.
      if (vite.exitCode !== null) throw new Error("Vite did not start.");
      await Bun.sleep(100);
    }
    // The page may be another Vite's, drawn as another platform.
    if (vite.exitCode !== null) throw new Error("Another Vite is running on port 5173. Stop it first.");
  } catch (error) {
    vite.kill();
    throw error;
  }
  return { url, stop: () => vite.kill() };
}
