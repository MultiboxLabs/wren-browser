import { describe, expect, test } from "bun:test";
import { nextHoldout } from "./holdouts";

const has =
  (...keys: string[]) =>
  (key: string) =>
    keys.includes(key);

describe("nextHoldout", () => {
  test("is the active tab's row as its container folds, and none of another's", () => {
    expect(nextHoldout(undefined, true, "a", has("a", "b"))).toEqual({ key: "a", opening: false });
    expect(nextHoldout(undefined, true, "c", has("a", "b"))).toBeUndefined();
    expect(nextHoldout(undefined, true, undefined, has("a"))).toBeUndefined();
  });

  test("stays as its tab stops being active, until another of the container's takes its place", () => {
    const was = { key: "a", opening: false };
    expect(nextHoldout(was, true, "c", has("a", "b"))).toEqual(was);
    expect(nextHoldout(was, true, undefined, has("a", "b"))).toEqual(was);
    expect(nextHoldout(was, true, "b", has("a", "b"))).toEqual({ key: "b", opening: false });
  });

  test("goes once its tab closes", () => {
    expect(nextHoldout({ key: "a", opening: false }, true, undefined, has("b"))).toBeUndefined();
  });

  test("stays while its container opens, whichever tab is active, and none comes then", () => {
    expect(nextHoldout({ key: "a", opening: false }, false, "b", has("a", "b"))).toEqual({ key: "a", opening: true });
    expect(nextHoldout(undefined, false, "a", has("a"))).toBeUndefined();
  });
});
