// Tests that Wren Components' version goes up as its service worker changes.
// Chromium keeps an extension's worker in each profile and takes the new one
// only with a new version, so without one a profile runs the old worker, while
// a new profile, as a test has, runs the new.

import { expect, test } from "bun:test";
import { fileURLToPath } from "node:url";

const folder = fileURLToPath(new URL("../../extensions/wren-components/", import.meta.url));

/** The version the worker last changed in, and the digest of its scripts then. */
const LAST = { version: "0.1.4", digest: "e63cf58237ea6c9d" };

test("a changed worker has a new version", async () => {
  const { version } = await Bun.file(`${folder}manifest.json`).json();
  const workers = [...new Bun.Glob("*/worker.js").scanSync(folder)].map((path) => path.replaceAll("\\", "/"));
  const scripts = ["background.js", "app-port.js", ...workers.sort()];
  const hash = new Bun.CryptoHasher("sha256");
  for (const path of scripts) {
    const text = await Bun.file(folder + path).text();
    hash.update(`${path}\n${text.replaceAll("\r\n", "\n")}`);
  }
  // It fails? Raise the manifest's version, then put it and the new digest in LAST.
  expect({ version, digest: hash.digest("hex").slice(0, 16) }).toEqual(LAST);
});
