import { describe, expect, test } from "bun:test";
import { strings } from "@/strings";
import { searchSettings } from "./pane-list";

describe("searchSettings", () => {
  test("matches General for Warn Before Quitting only when quit warning is supported", () => {
    const query = strings.menus.app.warnBeforeQuitting;

    const supported = searchSettings(query, "stable", true);
    expect(supported.sections.flatMap((section) => section.panes.map((pane) => pane.id))).toEqual(["general"]);

    const unsupported = searchSettings(query, "stable", false);
    expect(unsupported.sections).toEqual([]);
  });

  test("still matches other General settings when quit warning is unsupported", () => {
    const result = searchSettings(strings.settings.defaultBrowser.makeDefault, "stable", false);
    expect(result.sections.flatMap((section) => section.panes.map((pane) => pane.id))).toEqual(["general"]);
  });

  test("matches Appearance for Auto-Hide Window Top Bar only where Wren draws a top bar", () => {
    const query = strings.settings.windowsAutoHideTopbar.name;
    const drawn = searchSettings(query, "stable", true, true);
    expect(drawn.sections.flatMap((section) => section.panes.map((pane) => pane.id))).toEqual(["appearance"]);
    expect(searchSettings(query, "stable", true, false).sections).toEqual([]);
  });

  test("finds Appearance by what Window Radius Offset is for", () => {
    const result = searchSettings("corners", "stable");
    expect(result.sections.flatMap((section) => section.panes.map((pane) => pane.id))).toEqual(["appearance"]);
  });
});
