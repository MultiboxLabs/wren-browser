import { describe, expect, test } from "bun:test";
import type { Suggestion, Suggestions } from "@/ipc";
import type { BangMatch } from "./bangs";
import {
  bangDisposition,
  defaultIndex,
  dispositionFor,
  fillOf,
  howOpens,
  isOpenTab,
  itemsOf,
  type OmniboxItem,
  type OmniboxTab,
  openHowOf,
  switchesToTab
} from "./items";

function makeSuggestion(overrides: Partial<Suggestion> = {}): Suggestion {
  return {
    index: 0,
    kind: "url",
    isDefault: false,
    deletable: false,
    hasTab: false,
    swap: false,
    contents: "example.com",
    description: "Example",
    fill: "https://example.com",
    inline: "",
    keyword: "",
    keywordName: "",
    icon: null,
    pedal: null,
    ...overrides
  };
}

function makeTab(id: number, url: string): OmniboxTab {
  return { id, title: `Tab ${id}`, url, favicon: null };
}

const sampleBang: BangMatch = {
  trigger: "gh",
  name: "GitHub",
  url: "https://github.com/search?q=wren",
  query: "wren",
  text: "!gh wren"
};

describe("omnibox itemsOf", () => {
  test("when idle, places active tab first, other tabs next, and filters out suggestions with hasTab", () => {
    const suggestions: Suggestions = {
      result: "1",
      suggestions: [
        makeSuggestion({ contents: "open", hasTab: true }),
        makeSuggestion({ index: 4, contents: "history", hasTab: false })
      ]
    };
    const tabs = { list: [makeTab(1, "https://a.test"), makeTab(2, "https://b.test")], active: 2 };

    const items = itemsOf(suggestions, true, tabs, sampleBang);
    expect(items.map((item) => item.type)).toEqual(["tab", "tab", "suggestion"]);
    expect(items[0]).toMatchObject({ type: "tab", current: true, tab: { id: 2 } });
    expect(items[1]).toMatchObject({ type: "tab", current: false, tab: { id: 1 } });
    // By its place in Chromium's set, whatever the list leaves out.
    expect(items[2]).toMatchObject({ type: "suggestion", index: 4 });
  });

  test("when not idle, prepends matched bang before all Chromium suggestions", () => {
    const suggestions: Suggestions = {
      result: "2",
      suggestions: [
        makeSuggestion({ contents: "s0", hasTab: true }),
        makeSuggestion({ contents: "s1", isDefault: true })
      ]
    };
    const tabs = { list: [makeTab(1, "https://a.test")], active: 1 };

    const withBang = itemsOf(suggestions, false, tabs, sampleBang);
    expect(withBang.map((item) => item.type)).toEqual(["bang", "suggestion", "suggestion"]);

    const withoutBang = itemsOf(suggestions, false, tabs, null);
    expect(withoutBang.map((item) => item.type)).toEqual(["suggestion", "suggestion"]);
  });
});

describe("omnibox howOpens", () => {
  test("a pedal of Wren's ignores the modifiers held, and a page or a pedal of Chromium's keeps them", () => {
    const pedal: OmniboxItem = { type: "suggestion", suggestion: makeSuggestion({ kind: "app-pedal" }), index: 0 };
    const chromium: OmniboxItem = { type: "suggestion", suggestion: makeSuggestion({ kind: "pedal" }), index: 0 };
    const page: OmniboxItem = { type: "suggestion", suggestion: makeSuggestion(), index: 0 };
    for (const how of ["new-tab", "background-tab", "new-window"] as const) {
      expect(howOpens(pedal, how)).toBe("default");
      expect(howOpens(chromium, how)).toBe(how);
      expect(howOpens(page, how)).toBe(how);
    }
  });
});

describe("defaultIndex, fillOf, isOpenTab, switchesToTab", () => {
  test("defaultIndex returns 0 when idle or bang is first, else Chromium default suggestion or 0", () => {
    const s0: OmniboxItem = { type: "suggestion", suggestion: makeSuggestion({ isDefault: false }), index: 0 };
    const s1: OmniboxItem = { type: "suggestion", suggestion: makeSuggestion({ isDefault: true }), index: 1 };
    const bangItem: OmniboxItem = { type: "bang", bang: sampleBang };

    expect(defaultIndex([s0, s1], true)).toBe(0);
    expect(defaultIndex([bangItem, s1], false)).toBe(0);
    expect(defaultIndex([s0, s1], false)).toBe(1);
    expect(defaultIndex([s0], false)).toBe(0);
  });

  test("fillOf extracts text for bang, URL for tab, and fill for suggestion", () => {
    expect(fillOf({ type: "bang", bang: sampleBang })).toBe("!gh wren");
    expect(fillOf({ type: "tab", tab: makeTab(1, "https://wren.test"), current: true })).toBe("https://wren.test");
    expect(fillOf({ type: "suggestion", suggestion: makeSuggestion({ fill: "wren browser" }), index: 0 })).toBe(
      "wren browser"
    );
  });

  test("isOpenTab and switchesToTab identify open-tab suggestions and tab rows", () => {
    const openTabSuggestion = makeSuggestion({ kind: "open-tab", hasTab: true });
    const urlWithTab = makeSuggestion({ kind: "url", hasTab: true });
    expect(isOpenTab(openTabSuggestion)).toBe(true);
    expect(isOpenTab(urlWithTab)).toBe(false);

    expect(switchesToTab({ type: "tab", tab: makeTab(1, "https://a.test"), current: false }, "new-tab")).toBe(true);
    expect(switchesToTab({ type: "suggestion", suggestion: openTabSuggestion, index: 0 }, "current")).toBe(true);
    expect(switchesToTab({ type: "suggestion", suggestion: urlWithTab, index: 0 }, "current")).toBe(false);
    expect(switchesToTab({ type: "bang", bang: sampleBang }, "current")).toBe(false);
  });
});

describe("openHowOf, dispositionFor, bangDisposition", () => {
  test("openHowOf maps modifier keys cleanly on macOS", () => {
    expect(openHowOf({ metaKey: false, ctrlKey: false, altKey: false, shiftKey: false }, true)).toBe("default");
    expect(openHowOf({ metaKey: true, ctrlKey: false, altKey: false, shiftKey: false }, true)).toBe("background-tab");
    expect(openHowOf({ metaKey: true, ctrlKey: false, altKey: false, shiftKey: true }, true)).toBe("new-tab");
    expect(openHowOf({ metaKey: false, ctrlKey: true, altKey: false, shiftKey: false }, true)).toBe("default");
    expect(openHowOf({ metaKey: false, ctrlKey: false, altKey: false, shiftKey: true }, true)).toBe("new-window");
    expect(openHowOf({ metaKey: false, ctrlKey: false, altKey: true, shiftKey: false }, true)).toBe("new-tab");
  });

  test("openHowOf maps modifier keys cleanly on non-macOS", () => {
    expect(openHowOf({ metaKey: false, ctrlKey: false, altKey: false, shiftKey: false }, false)).toBe("default");
    expect(openHowOf({ metaKey: false, ctrlKey: true, altKey: false, shiftKey: false }, false)).toBe("background-tab");
    expect(openHowOf({ metaKey: false, ctrlKey: true, altKey: false, shiftKey: true }, false)).toBe("new-tab");
    expect(openHowOf({ metaKey: true, ctrlKey: false, altKey: false, shiftKey: false }, false)).toBe("default");
    expect(openHowOf({ metaKey: false, ctrlKey: false, altKey: false, shiftKey: true }, false)).toBe("new-window");
    expect(openHowOf({ metaKey: false, ctrlKey: false, altKey: true, shiftKey: false }, false)).toBe("new-tab");
  });

  test("dispositionFor respects explicit window/background modifiers, open-tab switch, and target", () => {
    const regular = makeSuggestion({ kind: "search", hasTab: false });
    const openTab = makeSuggestion({ kind: "open-tab", hasTab: true });

    expect(dispositionFor(regular, "current", "default")).toBe("current");
    expect(dispositionFor(regular, "new-tab", "default")).toBe("new-tab");
    expect(dispositionFor(regular, "current", "new-tab")).toBe("new-tab");
    expect(dispositionFor(regular, "current", "background-tab")).toBe("background-tab");
    expect(dispositionFor(regular, "new-tab", "new-window")).toBe("new-window");
    expect(dispositionFor(regular, "new-row", "default")).toBe("new-row");
    expect(dispositionFor(openTab, "new-tab", "default")).toBe("switch");
    expect(dispositionFor(openTab, "current", "new-window")).toBe("new-window");
    expect(dispositionFor(openTab, "current", "background-tab")).toBe("background-tab");
  });

  test("bangDisposition converts new-window into new-tab and keeps background-tab", () => {
    expect(bangDisposition("current", "default")).toBe("current");
    expect(bangDisposition("new-tab", "default")).toBe("new-tab");
    expect(bangDisposition("current", "new-tab")).toBe("new-tab");
    expect(bangDisposition("current", "new-window")).toBe("new-tab");
    expect(bangDisposition("new-row", "default")).toBe("new-row");
    expect(bangDisposition("current", "background-tab")).toBe("background-tab");
  });
});
