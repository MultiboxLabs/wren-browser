import { describe, expect, test } from "bun:test";
import { strings } from "@/strings";
import { searchSettings } from "./pane-list";

const all = { quitWarning: true, topBar: true, sidebar: true, marginsOptional: true };

describe("searchSettings", () => {
  test("matches General for Warn Before Quitting only when quit warning is supported", () => {
    const query = strings.menus.app.warnBeforeQuitting;

    const supported = searchSettings(query, "stable", all);
    expect(supported.sections.flatMap((section) => section.panes.map((pane) => pane.id))).toEqual(["general"]);

    const unsupported = searchSettings(query, "stable", { ...all, quitWarning: false });
    expect(unsupported.sections).toEqual([]);
  });

  test("still matches other General settings when quit warning is unsupported", () => {
    const result = searchSettings(strings.settings.defaultBrowser.makeDefault, "stable", {
      ...all,
      quitWarning: false
    });
    expect(result.sections.flatMap((section) => section.panes.map((pane) => pane.id))).toEqual(["general"]);
  });

  test("matches Appearance for Auto-Hide Window Top Bar only where the window has a top bar", () => {
    const query = strings.settings.autoHideTopBar.name;
    const drawn = searchSettings(query, "stable", all);
    expect(drawn.sections.flatMap((section) => section.panes.map((pane) => pane.id))).toEqual(["appearance"]);
    expect(searchSettings(query, "stable", { ...all, topBar: false }).sections).toEqual([]);
  });

  test("matches Appearance for where the address bar goes only where there is a sidebar", () => {
    const query = strings.settings.addressBar.abovePage;
    const offered = searchSettings(query, "stable", all);
    expect(offered.sections.flatMap((section) => section.panes.map((pane) => pane.id))).toEqual(["appearance"]);
    expect(searchSettings(query, "stable", { ...all, sidebar: false }).sections).toEqual([]);
  });

  test("finds Appearance by what Window Radius Offset is for", () => {
    const result = searchSettings("corners", "stable", all);
    expect(result.sections.flatMap((section) => section.panes.map((pane) => pane.id))).toEqual(["appearance"]);
  });
});
