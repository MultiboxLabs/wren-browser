import { describe, expect, test } from "bun:test";
import type { MigrateRun, MigrateSource, StoreExtension, Survey } from "@/ipc";
import { accessOf, phaseOf, shareOf, storeExtensionsOf, summariesOf } from "./summary";

const source = (more: Partial<MigrateSource> = {}): MigrateSource => ({
  id: "s",
  name: "Source",
  icon: "",
  keepsSpaces: true,
  profiles: [],
  ...more
});
const extension = (id: string, name: string, enabled: boolean): StoreExtension => ({ id, name, icon: "", enabled });

test("Full Disk Access is asked for before the browser is to be closed, whoever needs it", () => {
  expect(accessOf(source(), [{}])).toBeUndefined();
  expect(accessOf(source({ access: "browserOpen" }), [{ access: "fullDiskAccess" }])).toBe("fullDiskAccess");
  expect(accessOf(source(), [{}, { access: "browserOpen" }])).toBe("browserOpen");
  expect(accessOf(undefined, [])).toBeUndefined();
});

test("an extension two profiles have is listed once, on if either has it on", () => {
  const listed = storeExtensionsOf([
    { extensions: [extension("b", "Beta", false), extension("a", "Alpha", true)] },
    { extensions: [extension("b", "Beta", true), extension("a", "Alpha", false)] },
    {}
  ]);
  expect(listed.map(({ name, enabled }) => [name, enabled])).toEqual([
    ["Alpha", true],
    ["Beta", true]
  ]);
});

describe("summariesOf", () => {
  const surveys: Survey[] = [
    { spaces: { spaces: 2, pins: 5 }, bookmarks: 3, history: 0 },
    { spaces: { spaces: 1, pins: 1 }, bookmarks: 4, cookies: 9 }
  ];

  test("sums what the profiles have, and leaves out what none has", () => {
    expect(summariesOf(source(), surveys, [])).toEqual([
      { thing: "spaces", count: 3, pins: 6 },
      { thing: "bookmarks", count: 7 },
      { thing: "cookies", count: 9 }
    ]);
  });

  test("counts spaces only of a source that keeps them, and none of a profile that is locked", () => {
    expect(summariesOf(source({ keepsSpaces: false }), surveys, []).map(({ thing }) => thing)).not.toContain("spaces");
    expect(summariesOf(source(), [...surveys, { spaces: "locked" }], [])[0]).toEqual({
      thing: "spaces",
      count: 0,
      locked: true
    });
  });

  test("counts each extension once", () => {
    expect(summariesOf(source(), [{}], [extension("a", "Alpha", false)])).toEqual([{ thing: "extensions", count: 1 }]);
  });
});

test("the page waits, has nothing, lets the user choose, or shows the run", () => {
  const context = { incognito: false, profile: null, profiles: [] };
  const run = (finished: boolean) => ({ source: "s", things: [], finished, stopped: false }) as MigrateRun;
  expect(phaseOf({})).toBe("loading");
  expect(phaseOf({ context })).toBe("loading");
  expect(phaseOf({ context, sources: [] })).toBe("none");
  expect(phaseOf({ context, sources: [source()], run: null })).toBe("choose");
  expect(phaseOf({ run: run(false) })).toBe("flying");
  expect(phaseOf({ context, sources: [source()], run: run(true) })).toBe("landed");
  expect(phaseOf({ context: { ...context, incognito: true }, run: run(false) })).toBe("incognito");
});

test("a thing's share done never passes the whole, and one that failed is done with", () => {
  expect(shareOf({ state: "flying", done: 1, total: 4 })).toBe(0.25);
  expect(shareOf({ state: "flying", done: 9, total: 4 })).toBe(1);
  expect(shareOf({ state: "flying", done: 3, total: 0 })).toBe(0);
  expect(shareOf({ state: "failed", done: 0, total: 4 })).toBe(1);
});
