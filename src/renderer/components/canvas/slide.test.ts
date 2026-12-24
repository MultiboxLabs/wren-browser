import { describe, expect, test } from "bun:test";
import type { Row } from "./layout";
import { nextStop, type Stop } from "./slide";

const rows = (...ids: string[]): Row[] => ids.map((id, at) => ({ id, at, tabs: [at], starts: [0], widths: [1] }));
const at = (id: string, at: number, span: Stop["span"] = null): Stop => ({ space: 1, id, at, by: 0, span });

describe("nextStop", () => {
  test("slides past the rows between", () => {
    const all = rows("a", "b", "c", "d");
    expect(nextStop(at("a", 0), 1, all[3], all)).toEqual({ ...at("d", 3), span: { first: 0, last: 3 } });
    expect(nextStop(at("c", 2), 1, all[1], all).span).toEqual({ first: 1, last: 2 });
  });

  test("is simply there at first, in another space, and in the place of a row that closed", () => {
    const all = rows("a", "b");
    expect(nextStop(null, 1, all[1], all)).toEqual(at("b", 1));
    expect(nextStop(at("a", 0), 2, all[1], all).span).toBeNull();
    // "x" closed, and "b" took its place.
    expect(nextStop(at("x", 1), 1, all[1], all).span).toBeNull();
  });

  test("a row that opens above moves the one that showed, and the canvas slides from there", () => {
    const all = rows("new", "a");
    expect(nextStop(at("a", 0), 1, all[0], all)).toEqual({ ...at("new", 0), by: 1, span: { first: 0, last: 1 } });
    // Opened behind, it moves nothing that shows.
    expect(nextStop(at("a", 0), 1, all[1], all)).toEqual({ ...at("a", 1), by: 1 });
  });

  test("turned back on its way, it still draws the rows it is among", () => {
    const all = rows("a", "b", "c");
    const onItsWay = at("c", 2, { first: 0, last: 2 });
    expect(nextStop(onItsWay, 1, all[1], all).span).toEqual({ first: 0, last: 2 });
  });
});
