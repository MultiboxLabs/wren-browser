// Draws each pane, and finds every row it shows by the pane's own entries
// for the search, so a row added to one is added to the other.

import { afterAll, beforeAll, describe, expect, spyOn, test } from "bun:test";
import * as React from "react";
import type { ComponentType } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { TooltipProvider } from "@/components/ui/tooltip/tooltip";
import * as corner from "@/features/window/window-corner";
import type { AddressBar, LayoutMode, Settings } from "@/ipc";
import { DEFAULT_SETTINGS } from "@/stores/settings";
import { strings } from "@/strings";
import type { PaneProps, PaneSetting } from "./pane";
import { AboutPane, aboutSettings } from "./panes/about";
import { acknowledgementsPage } from "./panes/acknowledgements";
import { AppearancePane, appearanceSettings } from "./panes/appearance";
import { AutofillPane, autofillSettings } from "./panes/autofill";
import { ExtensionsPane, extensionsSettings } from "./panes/extensions";
import { GeneralPane, generalSettings } from "./panes/general";
import { PrivacyPane, privacySettings } from "./panes/privacy";
import { ShortcutsPane, shortcutsSettings } from "./panes/shortcuts/shortcuts";
import { TabsPane, tabsSettings } from "./panes/tabs";

const unescaped = (text: string) =>
  text
    .replaceAll("&#x27;", "'")
    .replaceAll("&quot;", '"')
    .replaceAll("&lt;", "<")
    .replaceAll("&gt;", ">")
    .replaceAll("&amp;", "&");

/** The names of the rows a pane draws with `values`. */
function rowsOf(Content: ComponentType<PaneProps>, values: Settings) {
  const drawn = renderToStaticMarkup(
    <TooltipProvider>
      <Content
        settings={{ values, read: true, ready: true, update: () => {} }}
        quitWarning={{ state: { supported: true, on: true, managed: false }, set: () => {} }}
        open={() => {}}
      />
    </TooltipProvider>
  );
  // A row's name comes first in its text (`RowLabel` in group.tsx), or is a
  // set of choices' legend (`PreviewChoices` in controls.tsx).
  const names = drawn.matchAll(
    /<span class="flex min-w-0 flex-1 flex-col gap-0\.5"><span[^>]*>([^<]*)<|<legend[^>]*>([^<]*)</g
  );
  return [...names].map(([, row, legend]) => unescaped(row ?? legend));
}

// Every row that comes and goes with a setting is drawn in one of these.
const layouts: LayoutMode[] = ["vertical", "stack"];
const addressBars: AddressBar[] = ["sidebar", "top"];
const variants = layouts.flatMap((layoutMode) =>
  addressBars.map((addressBar) => ({ ...DEFAULT_SETTINGS, layoutMode, addressBar }))
);

// Until the updater says how it is, its row has only the app's name.
const UPDATER = strings.common.app.name;

const panes: [string, ComponentType<PaneProps>, PaneSetting[]][] = [
  ["General", GeneralPane, generalSettings],
  ["Appearance", AppearancePane, appearanceSettings],
  ["Tabs", TabsPane, tabsSettings],
  ["Privacy", PrivacyPane, privacySettings],
  ["Autofill", AutofillPane, autofillSettings],
  ["Extensions", ExtensionsPane, extensionsSettings],
  ["Shortcuts", ShortcutsPane, shortcutsSettings],
  ["About", AboutPane, aboutSettings],
  ["Acknowledgements", acknowledgementsPage.Content, aboutSettings]
];

describe("each pane's rows", () => {
  // Drawn with no page, a store has no server's value to give, so it gives the page's.
  let stood: ReturnType<typeof spyOn>[];
  beforeAll(() => {
    stood = [
      spyOn(React, "useSyncExternalStore").mockImplementation((_, value) => value()),
      // The radius Wren expects of the window's corners is read off the page.
      spyOn(corner, "expectedWindowRadius").mockReturnValue(16)
    ];
  });
  afterAll(() => stood.forEach((each) => each.mockRestore()));

  test.each(panes)("%s lists each for the search", (_, Content, settings) => {
    const rows = new Set(variants.flatMap((values) => rowsOf(Content, values)));
    rows.delete(UPDATER);
    expect(rows.size).toBeGreaterThan(0);
    const listed = new Set(settings.map(({ name }) => name));
    expect([...rows].filter((name) => !listed.has(name))).toEqual([]);
  });
});
