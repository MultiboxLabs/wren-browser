import { expect, test } from "bun:test";
import { clearsSearch } from "./search-field";

const pressed = (key: string, field: { type?: string; value?: string } | null) =>
  clearsSearch({ key, target: field as EventTarget | null });

test("Escape is a search's own only while there is text to clear", () => {
  expect(pressed("Escape", { type: "search", value: "star" })).toBe(true);
  expect(pressed("Escape", { type: "search", value: "" })).toBe(false);
  expect(pressed("Enter", { type: "search", value: "star" })).toBe(false);
});

test("Escape in any other field, or in none, closes what it is in", () => {
  expect(pressed("Escape", { type: "text", value: "Work" })).toBe(false);
  expect(pressed("Escape", {})).toBe(false);
  expect(pressed("Escape", null)).toBe(false);
});
