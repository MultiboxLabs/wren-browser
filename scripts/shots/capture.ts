// A shot's picture: captured from the app's windows once they are still
// (capture.swift), and saved as the website takes it.
import { $ } from "bun";
import { mkdir, stat } from "node:fs/promises";
import { join } from "node:path";
import type { ScreenFrame } from "../../src/renderer/ipc/client";

const SOURCE = "scripts/shots/capture.swift";
const BUILT = "target/shots/capture";

/**
 * What is cut from each side of the window, in pixels: the system's 1px dark
 * outline, and the light rim inside it.
 */
export const EDGE = 2;

/** How many times a window is captured before it is said never to be still. */
const TRIES = 20;

/**
 * Builds the capture tool if it has changed, and answers the room for windows
 * on the display to take the shots on. Fails if the tool or `cwebp` can't be
 * used.
 */
export async function prepareCapture(): Promise<ScreenFrame> {
  if (!Bun.which("cwebp")) throw new Error("cwebp is not installed: brew install webp.");
  const [source, built] = await Promise.all([stat(SOURCE), stat(BUILT).catch(() => null)]);
  if (!built || built.mtimeMs < source.mtimeMs) {
    await mkdir("target/shots", { recursive: true });
    await $`swiftc -parse-as-library -O -o ${BUILT} ${SOURCE}`;
  }
  const { exitCode, stdout, stderr } = await $`${BUILT} --display`.nothrow().quiet();
  if (exitCode !== 0) throw new Error(stderr.toString().trim());
  return JSON.parse(stdout.toString());
}

/** Captures process `pid`'s windows into `folder` once two captures in a row are the same, and answers the PNG. */
export async function captureStill(pid: number, folder: string) {
  let last = "";
  for (let tries = 0; tries < TRIES; tries++) {
    const file = join(folder, `capture-${tries % 2}.png`);
    const { exitCode, stderr } = await $`${BUILT} ${String(pid)} ${file}`.nothrow().quiet();
    if (exitCode !== 0) throw new Error(stderr.toString().trim());
    const now = Bun.hash(await Bun.file(file).arrayBuffer()).toString();
    if (now === last) return file;
    last = now;
    await Bun.sleep(400);
  }
  throw new Error("The window never came to rest.");
}

/** Brings process `pid`'s windows in front of every other app's. */
export async function bringForward(pid: number) {
  const { exitCode, stderr } = await $`${BUILT} --front ${String(pid)}`.nothrow().quiet();
  if (exitCode !== 0) throw new Error(stderr.toString().trim());
}

/** A crop rectangle in pixels, relative to inside the window's `EDGE`. */
export type PixelRegion = [x: number, y: number, width: number, height: number];

/** Saves `picture` as WebP, at the size it was taken: `width` by `height` pixels of it, or `region` inside the window's edge. */
export async function save(picture: string, [width, height]: [number, number], file: string, region?: PixelRegion) {
  // A PNG's width and height are the 8 bytes from its 16th. A screen too small for the window makes it smaller.
  const header = new DataView(await Bun.file(picture).slice(16, 24).arrayBuffer());
  const [taken, high] = [header.getUint32(0), header.getUint32(4)];
  if (taken < width + 2 * EDGE || high < height + 2 * EDGE)
    throw new Error(`The window is ${taken / 2} × ${high / 2} points, too small for this shot. Use a larger display.`);
  const [x, y, cropW, cropH] = region ?? [0, 0, width, height];
  if (x < 0 || y < 0 || cropW <= 0 || cropH <= 0 || x + cropW > width || y + cropH > height)
    throw new Error(`Crop ${[x, y, cropW, cropH].join(",")} falls outside the ${width} × ${height} window.`);
  const crop = [EDGE + x, EDGE + y, cropW, cropH].map(String);
  await $`cwebp -quiet -q 85 -crop ${crop} ${picture} -o ${file}`;
}
