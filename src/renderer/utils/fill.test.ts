import { describe, expect, test } from "bun:test";
import { createElement, Fragment, isValidElement } from "react";
import { fill } from "./fill";

describe("fill", () => {
  test("replaces string and numeric placeholders and returns a plain string", () => {
    expect(fill("From {browser}.", { browser: "Safari" })).toBe("From Safari.");
    expect(fill("{a} and {b} and {a}", { a: "first", b: "second" })).toBe("first and second and first");
    expect(fill("{count} tabs", { count: 1234 })).toBe(`${(1234).toLocaleString()} tabs`);
    expect(fill("No placeholders", {})).toBe("No placeholders");
  });

  test("returns a Fragment when any placeholder value is a React element", () => {
    const target = createElement("strong", null, "Work");
    const result = fill("Open in {target} now", { target });
    expect(isValidElement(result)).toBe(true);
    if (isValidElement<{ children: unknown[] }>(result)) {
      expect(result.type).toBe(Fragment);
      expect(result.props.children).toEqual(["Open in ", target, " now"]);
    }
  });
});
