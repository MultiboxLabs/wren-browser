import { expect, test } from "bun:test";
import { readdirSync, readFileSync } from "fs";
import { join } from "path";
import { COLOURS, CORNERS, CURVES, DURATIONS, nameOf, namesOf, PALETTE, SHADOWS, SURFACES, TYPE } from "./theme-names";

const renderer = join(import.meta.dir, "../..");
const read = (file: string) => readFileSync(join(renderer, file), "utf8");
// The files of a folder, with the `/` of an import on Windows too.
const inFolder = (folder: string, extension: string) =>
  readdirSync(join(renderer, folder), { recursive: true, encoding: "utf8" })
    .filter((file) => file.endsWith(extension))
    .map((file) => join(folder, file).replaceAll("\\", "/"));

const FILES = ["index.css", ...inFolder("components/ui", ".css")];

// What `pattern` names in the files, each once.
const found = (pattern: RegExp, files: string[]) => {
  const names = files.flatMap((file) => [...read(file).matchAll(pattern)].map(([, name]) => name));
  expect(names).not.toBeEmpty();
  return [...new Set(names)].sort();
};
// The theme's names of a kind: `--radius-control` is `control`.
const named = (kind: string, files = FILES) => found(new RegExp(`^ *--${kind}-([a-z0-9-]+):`, "gm"), files);
const shown = (classes: string[]) => classes.map(nameOf).sort();
const classOf = ({ className }: { className: string }) => className;

test("the design page shows every size, corner, shadow, duration and curve the pages share", () => {
  expect(shown(CORNERS)).toEqual(named("radius"));
  expect(shown(TYPE.map(classOf))).toEqual(named("text"));
  expect(shown(SHADOWS)).toEqual(named("shadow"));
  expect(shown(DURATIONS.map(classOf))).toEqual(named("transition-duration"));
  expect(shown(CURVES.map(classOf))).toEqual(named("ease"));
});

test("the design page shows every colour the pages share, and the palette's", () => {
  expect(COLOURS.flatMap(({ colours }) => colours.flatMap(namesOf)).sort()).toEqual(named("color", ["index.css"]));
  expect(PALETTE.flatMap(namesOf).sort()).toEqual(named("color", ["components/ui/palette.css"]));
});

test("the design page shows every kind of surface", () => {
  expect([...SURFACES].sort()).toEqual(found(/^ *\.(surface-[a-z-]+) \{/gm, ["components/ui/surface.css"]));
});

test("the design page shows every shared control", () => {
  const page = inFolder("pages/design", ".tsx").map(read).join("\n");
  const missing = inFolder("components/ui", ".tsx")
    .map((file) => file.replace(/\.tsx$/, ""))
    // What draws the tooltip, for `Tooltip`, and a popover's lines, for `Popover`.
    .filter((file) => !["components/ui/tooltip/tooltip-surface", "components/ui/popover/popover-rim"].includes(file))
    .filter((file) => !page.includes(`"@/${file}"`));
  expect(missing).toEqual([]);
});
