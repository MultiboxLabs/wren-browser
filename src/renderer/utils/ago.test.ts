import { expect, test } from "bun:test";
import { ago } from "./ago";

const said = (value: number, unit: Intl.RelativeTimeFormatUnit, numeric: "auto" | "always") =>
  new Intl.RelativeTimeFormat(undefined, { numeric }).format(value, unit);

test("a time is said in its largest whole unit", () => {
  const hour = 60 * 60 * 1000;
  expect(ago(0, 2.5 * hour)).toBe(said(-2, "hour", "auto"));
  expect(ago(0, 24 * hour)).toBe(said(-1, "day", "auto"));
  expect(ago(0, 24 * hour, true)).toBe(said(-1, "day", "always"));
});

test("under a minute is now, or no seconds ago and never to come", () => {
  expect(ago(0, 5000)).toBe(said(0, "second", "auto"));
  expect(ago(0, 5000, true)).toBe(said(-0, "second", "always"));
  expect(ago(0, 5000, true)).not.toBe(said(0, "second", "always"));
});
