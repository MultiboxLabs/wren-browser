import { describe, expect, test } from "bun:test";
import type { Suggestion, Suggestions } from "@/ipc";
import {
  completedAddress,
  empty,
  type Field,
  inKeyword,
  isIdle,
  movedBack,
  movedBy,
  outOfKeyword,
  shownIn,
  withCompletion,
  withSuggestions,
  withTyped
} from "./field-state";
import type { OmniboxTabs } from "./items";

const none: OmniboxTabs = { list: [] };

const suggestion = (fill: string, more: Partial<Suggestion> = {}): Suggestion => ({
  index: 0,
  kind: "search",
  isDefault: false,
  deletable: false,
  hasTab: false,
  swap: false,
  contents: fill,
  description: "",
  fill,
  inline: "",
  keyword: "",
  keywordName: "",
  icon: null,
  pedal: null,
  ...more
});
const answer = (...suggestions: Suggestion[]): Suggestions => ({ result: "1", suggestions });
const youtube = suggestion("youtube.com", { isDefault: true, inline: "tube.com" });
const search = suggestion("you search");

/** A field opened empty, with `typed` in it. */
const typing = (typed: string): Field => withTyped({ ...empty, start: "" }, typed, false);

describe("a completion", () => {
  test("is the default suggestion's, for the text it was asked about", () => {
    const field = withSuggestions(typing("you"), answer(youtube, search), "you", none);
    expect(field).toMatchObject({ inline: "tube.com", selected: 0, moved: false });
    expect(shownIn(field, none)).toBe("youtube.com");
  });

  test("of an older text leaves the one that shows", () => {
    const field = withTyped(withSuggestions(typing("you"), answer(youtube), "you", none), "yout", false);
    expect(field.inline).toBe("ube.com");
    expect(withSuggestions(field, answer(youtube), "you", none).inline).toBe("ube.com");
  });

  test("goes as something else is typed, and after a deletion or a paste", () => {
    const field = withSuggestions(typing("you"), answer(youtube), "you", none);
    expect(withTyped(field, "your", false).inline).toBe("");
    expect(withTyped(field, "yout", true).inline).toBe("");
  });

  test("is not drawn over what the field opened on, untouched", () => {
    const field: Field = { ...empty, start: "you", typed: "you" };
    expect(isIdle(field)).toBe(true);
    expect(withSuggestions(field, answer(youtube), "you", none).inline).toBe("");
  });

  test("is typed as the caret moves, and a later answer for less adds nothing", () => {
    const field = withCompletion(withSuggestions(typing("you"), answer(youtube), "you", none));
    expect(field).toMatchObject({ typed: "youtube.com", inline: "" });
    expect(withSuggestions(field, answer(youtube), "you", none).inline).toBe("");
  });
});

describe("the keys through the list", () => {
  const field = withSuggestions(typing("you"), answer(youtube, search), "you", none);

  test("put each row's text in the field, and what was typed back on the default, round either end", () => {
    const down = movedBy(field, 1, none);
    expect(down).toMatchObject({ selected: 1, moved: true });
    expect(shownIn(down, none)).toBe("you search");
    expect(movedBy(down, 1, none)).toMatchObject({ selected: 0, moved: false });
    expect(movedBy(field, -1, none)).toMatchObject({ selected: 1, moved: true });
  });

  test("bring back what was typed, and move nowhere in an empty list", () => {
    expect(movedBack(movedBy(field, 1, none), none)).toMatchObject({ selected: 0, moved: false });
    const bare = typing("you");
    expect(movedBy(bare, 1, none)).toBe(bare);
  });

  test("keep the row moved to as the list changes, as far as it still goes", () => {
    const down = movedBy(field, 1, none);
    expect(withSuggestions(down, answer(youtube, search, search), "you", none)).toMatchObject({
      selected: 1,
      moved: true
    });
    expect(withSuggestions(down, answer(youtube), "you", none).selected).toBe(0);
    expect(withSuggestions(down, null, "you", none).moved).toBe(false);
  });
});

test("keyword mode keeps what was typed after the keyword, and gives it back on the way out", () => {
  const engine = suggestion("youtube.com", { keyword: "youtube.com", keywordName: "YouTube" });
  const field = inKeyword(typing("youtube.com lofi  beats"), engine);
  expect(field).toMatchObject({ keyword: { keyword: "youtube.com", name: "YouTube" }, typed: "lofi beats" });
  expect(outOfKeyword(field)).toMatchObject({ keyword: null, typed: "youtube.com lofi beats" });
  expect(outOfKeyword({ ...field, typed: "" }).typed).toBe("youtube.com");
});

test("Ctrl-Return completes a bare word alone", () => {
  expect(completedAddress(typing(" wren "))).toBe("www.wren.com");
  for (const typed of ["wren browser", "wren.org", "a/b", "localhost:80", ""])
    expect(completedAddress(typing(typed))).toBeNull();
  expect(completedAddress({ ...typing("wren"), moved: true })).toBeNull();
  expect(completedAddress({ ...typing("wren"), keyword: { keyword: "k", name: "K" } })).toBeNull();
});
