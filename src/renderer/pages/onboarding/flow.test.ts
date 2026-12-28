import { describe, expect, test } from "bun:test";
import type { MigrateSource } from "@/ipc";
import { defaultTheme } from "@/utils/theme/theme";
import { nextIndex, paintedFor, STEPS, stepsFor } from "./flow";
import type { Choices } from "./step";
import { AdBlock } from "./steps/ad-block";
import { Bring } from "./steps/bring";
import { Colour } from "./steps/colour";
import { DefaultBrowser } from "./steps/default-browser";
import { Icon } from "./steps/icon";
import { Import } from "./steps/import";
import { Migrating } from "./steps/migrating";

const choices = (more: Partial<Choices> = {}): Choices => ({
  spaces: false,
  icon: "lucide:dot",
  theme: defaultTheme(),
  adBlock: true,
  passwordManager: true,
  ...more
});
const source = { id: "s" } as MigrateSource;
const step = (Content: unknown) => STEPS.find((each) => each.Content === Content)!;
/** The step after `from`, once the user has chosen so. */
const after = (from: unknown, chosen: Choices) => {
  const index = nextIndex(step(from), chosen);
  return index === null ? null : stepsFor(chosen)[index].Content;
};

describe("nextIndex", () => {
  test("starting fresh goes on to the first space's icon, with nothing brought over", () => {
    expect(after(Import, choices({ importFrom: null }))).toBe(Icon);
  });

  test("a browser chosen has its things brought over first", () => {
    const chosen = choices({ importFrom: source });
    expect(after(Import, chosen)).toBe(Bring);
    expect(after(Bring, chosen)).toBe(Migrating);
    expect(after(Migrating, chosen)).toBe(Icon);
  });

  test("spaces that come over have icons and colours of their own", () => {
    expect(after(Migrating, choices({ importFrom: source, spaces: true }))).toBe(AdBlock);
  });

  test("a step that is no longer for the user, as one skipped, still has the one after it", () => {
    expect(after(Bring, choices({ importFrom: null }))).toBe(Icon);
  });

  test("there is none after the last", () => {
    expect(after(DefaultBrowser, choices())).toBeNull();
  });
});

test("the window is drawn in the first space's theme from the colour on, if the user makes one", () => {
  expect(paintedFor(step(Icon), choices())).toBe(false);
  expect(paintedFor(step(Colour), choices())).toBe(true);
  expect(paintedFor(step(AdBlock), choices())).toBe(true);
  expect(paintedFor(step(AdBlock), choices({ spaces: true }))).toBe(false);
});
