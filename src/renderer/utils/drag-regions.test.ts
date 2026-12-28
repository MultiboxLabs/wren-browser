import { afterEach, beforeEach, expect, test } from "bun:test";
import { holdDragRegions } from "./drag-regions";

const page = { documentElement: { dataset: {} as Record<string, string> } };
const held = () => "reordering" in page.documentElement.dataset;
const real = globalThis.document;

beforeEach(() => {
  globalThis.document = page as unknown as Document;
});
afterEach(() => {
  globalThis.document = real;
});

test("they come back as the last that holds them lets go", () => {
  const tab = holdDragRegions();
  const space = holdDragRegions();
  space();
  expect(held()).toBe(true);
  tab();
  expect(held()).toBe(false);
});

test("letting go twice lets go once", () => {
  const first = holdDragRegions();
  const second = holdDragRegions();
  first();
  first();
  expect(held()).toBe(true);
  second();
  expect(held()).toBe(false);
});
