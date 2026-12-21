import { describe, expect, test } from "bun:test";
import { parseVersion, shortVersionOf } from "./release";
import { deltaBases, type Published } from "./windows";

const ARCH = `windows-${process.arch}`;

/** A published release, with its Windows files or without. */
function release(shortVersion: string, windows = true): Published {
  const version = parseVersion(shortVersion);
  if (!version) throw new Error(shortVersion);
  const mac = [`Wren-${shortVersion}.zip`, `Wren-${shortVersion}.json`];
  return { version, files: windows ? [...mac, `Wren-${shortVersion}-${ARCH}.json`] : mac };
}

function basesOf(shortVersion: string, published: Published[]) {
  const version = parseVersion(shortVersion)!;
  const channel = version.beta === null ? "stable" : "beta";
  return deltaBases({ version, channel }, published).map(shortVersionOf);
}

describe("a Windows release's deltas", () => {
  test("the first has none", () => {
    expect(basesOf("1.0.0", [release("0.9.0", false)])).toEqual([]);
  });

  test("a stable release after a stable one has one, for both feeds", () => {
    expect(basesOf("1.2.0", [release("1.1.0"), release("1.0.0")])).toEqual(["1.1.0"]);
  });

  test("a stable release after a beta has one from each: the stable release for Stable, the beta for Beta", () => {
    const published = [release("1.2.0-beta.2"), release("1.2.0-beta.1"), release("1.1.0")];
    expect(basesOf("1.2.0", published)).toEqual(["1.1.0", "1.2.0-beta.2"]);
  });

  test("a beta's is from the release before it, of any kind", () => {
    expect(basesOf("1.3.0-beta.1", [release("1.2.0"), release("1.2.0-beta.2")])).toEqual(["1.2.0"]);
    expect(basesOf("1.3.0-beta.10", [release("1.3.0-beta.9"), release("1.2.0")])).toEqual(["1.3.0-beta.9"]);
  });

  test("a release with no Windows files, or a newer one, is passed over", () => {
    const published = [release("1.3.0"), release("1.2.1", false), release("1.2.0")];
    expect(basesOf("1.2.2", published)).toEqual(["1.2.0"]);
  });
});
