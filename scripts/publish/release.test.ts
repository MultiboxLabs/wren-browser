import { expect, test } from "bun:test";
import { buildOf, parseVersion } from "./release";

test("builds sort as their versions do, a beta before its release", () => {
  const versions = [
    "1.1.9",
    "1.2.0-beta.1",
    "1.2.0-beta.3",
    "1.2.0",
    "1.2.1-beta.1",
    "1.2.1",
    "1.10.0",
    "2.0.0-beta.1"
  ];
  const builds = versions.map((version) => buildOf(parseVersion(version)!));
  expect(builds).toEqual(builds.toSorted((a, b) => a - b));
  expect(new Set(builds).size).toBe(builds.length);
  // Installed copies compare these numbers, so they never change.
  expect(builds.slice(2, 4)).toEqual([1020003, 1020099]);
});
