import { describe, expect, test } from "bun:test";
import type { Suggestion } from "@/ipc";
import { engineQuery, shownSuggestions } from "./addresses";

const query = (text: string, cursor: number) => ({ text, cursor, keyword: null, noInline: false, onFocus: false });

describe("engineQuery", () => {
  test("asks for Chromium's page, the caret where it was in the rest of the address", () => {
    expect(engineQuery(query("wren://settings", 15))).toEqual(query("chrome://settings", 17));
    expect(engineQuery(query("wren://settings", 7))).toEqual(query("chrome://settings", 9));
  });

  test("leaves a caret in the scheme's name, and any other text", () => {
    expect(engineQuery(query("wren://settings", 2)).cursor).toBe(2);
    expect(engineQuery(query("https://example.com", 12))).toEqual(query("https://example.com", 12));
    expect(engineQuery(query("weather paris", 13))).toEqual(query("weather paris", 13));
  });
});

test("shownSuggestions shows Chromium's pages on the app's scheme, and changes nothing else", () => {
  const suggestion: Suggestion = {
    index: 0,
    kind: "url",
    isDefault: true,
    deletable: false,
    hasTab: false,
    swap: false,
    contents: "chrome://settings",
    description: "About chrome://settings",
    fill: "chrome://settings",
    inline: "",
    keyword: "",
    keywordName: "",
    icon: null,
    pedal: null
  };
  const web = { ...suggestion, contents: "example.com", fill: "https://example.com" };
  expect(shownSuggestions({ result: "7", suggestions: [suggestion, web] })).toEqual({
    result: "7",
    suggestions: [{ ...suggestion, contents: "wren://settings", fill: "wren://settings" }, web]
  });
});
