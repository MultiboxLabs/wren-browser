import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "fs";
import { join } from "path";
import { COLOURS, CORNERS, DURATIONS, nameOf, SHADOWS, TYPE } from "./theme-names";

const renderer = join(import.meta.dir, "../..");
const controls = readdirSync(join(renderer, "components/ui"), { recursive: true, encoding: "utf8" })
  .filter((file) => file.endsWith(".css"))
  .map((file) => join("components/ui", file));

// The theme's names of a kind: `--radius-control` is `control`.
const named = (kind: string, files: string[]) => {
  const names = files.flatMap((file) =>
    [...readFileSync(join(renderer, file), "utf8").matchAll(new RegExp(`^ *--${kind}-([a-z0-9-]+):`, "gm"))].map(
      ([, name]) => name
    )
  );
  expect(names).not.toBeEmpty();
  return [...new Set(names)].sort();
};
const shown = (classes: string[]) => classes.map(nameOf).sort();

test("the design page shows every corner, size, shadow and duration the pages share", () => {
  const files = ["index.css", ...controls];
  expect(shown(CORNERS)).toEqual(named("radius", files));
  expect(shown(TYPE)).toEqual(named("text", files));
  expect(shown(SHADOWS)).toEqual(named("shadow", files));
  expect(shown(DURATIONS)).toEqual(named("transition-duration", files));
});

// The palette's own (components/ui/palette.css) are only set on a surface
// that is one, so they have nothing to show here.
test("the design page shows every colour of index.css", () => {
  expect(shown(COLOURS)).toEqual(named("color", ["index.css"]));
});
