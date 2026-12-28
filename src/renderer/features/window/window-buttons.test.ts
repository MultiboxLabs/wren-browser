import { describe, expect, test } from "bun:test";
import { type ButtonsMode, buttonsModeFor, buttonsModeShowing } from "./window-buttons";

const MAC = true;
const WINDOWS = false;

/** Every mode a window laid out so can have, whatever the other settings. */
function modes(layout: "vertical" | "stack", nativeButtons: boolean) {
  const found = new Set<ButtonsMode>();
  for (const autoHide of [true, false])
    for (const addressBar of ["sidebar", "top"] as const)
      for (const margins of [true, false])
        found.add(buttonsModeFor({ layout, autoHide, addressBar, margins }, nativeButtons));
  return [...found].sort();
}

describe("buttonsModeFor", () => {
  test("each platform and layout has its own modes", () => {
    expect(modes("vertical", MAC)).toEqual(["sidebar"]);
    expect(modes("stack", MAC)).toEqual(["autoHide", "fixed"]);
    expect(modes("vertical", WINDOWS)).toEqual(["autoHide", "fixed", "page"]);
    expect(modes("stack", WINDOWS)).toEqual(["autoHide", "fixed"]);
  });

  test("the page has the window's buttons only with its address bar in the window's corner", () => {
    const page = { layout: "vertical", autoHide: false, addressBar: "top", margins: false } as const;
    expect(buttonsModeFor(page, WINDOWS)).toBe("page");
    expect(buttonsModeFor({ ...page, margins: true }, WINDOWS)).toBe("fixed");
    expect(buttonsModeFor({ ...page, addressBar: "sidebar" }, WINDOWS)).toBe("fixed");
    expect(buttonsModeFor({ ...page, autoHide: true }, WINDOWS)).toBe("autoHide");
  });
});

describe("buttonsModeShowing", () => {
  const splits = [{ id: "a", first: 1, second: 2, ratio: 0.5, stacked: false }];

  test("a split has the fixed bar in place of the page's", () => {
    expect(buttonsModeShowing("page", { splits, selected: 2 })).toBe("fixed");
    expect(buttonsModeShowing("page", { splits, selected: 3 })).toBe("page");
    expect(buttonsModeShowing("page", { splits, selected: null })).toBe("page");
    expect(buttonsModeShowing("autoHide", { splits, selected: 1 })).toBe("autoHide");
  });
});
