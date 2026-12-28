import { describe, expect, test } from "bun:test";
import { settle, settleSome } from "./settle";

describe("settle", () => {
  test("returns next when previous is undefined", () => {
    const next = [{ id: 1, title: "A" }];
    expect(settle(undefined, next)).toEqual([{ id: 1, title: "A" }]);
  });

  test("returns exact previous array reference when nothing changed", () => {
    const prev = [
      { id: 1, title: "A", active: true, group: null },
      { id: 2, title: "B", active: false, group: "g1" }
    ];
    const next = [
      { id: 1, title: "A", active: true, group: null },
      { id: 2, title: "B", active: false, group: "g1" }
    ];

    const result = settle(prev, next);
    expect(result).toBe(prev);
    expect(result[0]).toBe(prev[0]);
    expect(result[1]).toBe(prev[1]);
  });

  test("keeps identity of unchanged items while replacing changed items", () => {
    const prev = [
      { id: 1, title: "A", count: 0 },
      { id: 2, title: "B", count: 1 }
    ];
    const next = [
      { id: 1, title: "A", count: 0 },
      { id: 2, title: "B2", count: 1 }
    ];

    const result = settle(prev, next);
    expect(result).not.toBe(prev);
    expect(result[0]).toBe(prev[0]);
    expect(result[1]).toBe(next[1]);
  });

  test("reordering returns a new array while preserving each item's object reference", () => {
    const prev = [
      { id: "a", v: 1 },
      { id: "b", v: 2 }
    ];
    const next = [
      { id: "b", v: 2 },
      { id: "a", v: 1 }
    ];

    const result = settle(prev, next);
    expect(result).not.toBe(prev);
    expect(result[0]).toBe(prev[1]);
    expect(result[1]).toBe(prev[0]);
  });

  test("handles additions, removals, and differing field counts", () => {
    const prev = [{ id: 1, a: 1 } as { id: number; a: number; b?: number }];
    const added = settle(prev, [
      { id: 1, a: 1 },
      { id: 2, a: 2 }
    ]);
    expect(added).toHaveLength(2);
    expect(added[0]).toBe(prev[0]);

    const removed = settle(added, [{ id: 1, a: 1 }]);
    expect(removed).toHaveLength(1);
    expect(removed[0]).toBe(prev[0]);

    const extraKey = settle(prev, [{ id: 1, a: 1, b: 2 }]);
    expect(extraKey[0]).not.toBe(prev[0]);
    expect(extraKey[0].b).toBe(2);
  });
});

describe("settleSome", () => {
  const prev = [
    { id: 1, title: "One" },
    { id: 2, title: "Two" }
  ];

  test("puts in only what changed, and keeps the rest as the objects they were", () => {
    const next = settleSome(prev, [{ id: 2, title: "Second" }]);
    expect(next).toEqual([prev[0], { id: 2, title: "Second" }]);
    expect(next[0]).toBe(prev[0]);
    expect(prev[1].title).toBe("Two");
  });

  test("is the list it was if nothing changed, or the item isn't in it", () => {
    expect(settleSome(prev, [{ id: 2, title: "Two" }])).toBe(prev);
    expect(settleSome(prev, [{ id: 9, title: "Nine" }])).toBe(prev);
  });
});
