import { describe, expect, test } from "bun:test";
import { buildBangTable, findBangIn } from "./bangs";

describe("bangs", () => {
  const table = buildBangTable([
    ["YouTube", "https://www.youtube.com/results?search_query={{{s}}}", "yt", "youtube"],
    ["GitHub", "https://github.com/search?q={{{s}}}", "gh"],
    ["Subreddit", "https://www.reddit.com/r/{{{s}}}", "r"]
  ]);

  test("matches trigger at start, middle, or end, case-insensitively", () => {
    expect(findBangIn(table, "!yt lofi beats")).toEqual({
      trigger: "yt",
      name: "YouTube",
      url: "https://www.youtube.com/results?search_query=lofi%20beats",
      query: "lofi beats",
      text: "!yt lofi beats"
    });

    expect(findBangIn(table, "lofi !YT beats")).toEqual({
      trigger: "YT",
      name: "YouTube",
      url: "https://www.youtube.com/results?search_query=lofi%20beats",
      query: "lofi beats",
      text: "lofi !YT beats"
    });

    expect(findBangIn(table, "wren browser !gh")).toEqual({
      trigger: "gh",
      name: "GitHub",
      url: "https://github.com/search?q=wren%20browser",
      query: "wren browser",
      text: "wren browser !gh"
    });
  });

  test("uses origin when query is empty and preserves slashes in path searches", () => {
    expect(findBangIn(table, "!gh")).toEqual({
      trigger: "gh",
      name: "GitHub",
      url: "https://github.com",
      query: "",
      text: "!gh"
    });

    expect(findBangIn(table, "!r rust/top")).toEqual({
      trigger: "r",
      name: "Subreddit",
      url: "https://www.reddit.com/r/rust/top",
      query: "rust/top",
      text: "!r rust/top"
    });
  });

  test("passes over a word that names no bang, which stays in the query", () => {
    expect(findBangIn(table, "!wow !yt cats")).toMatchObject({ trigger: "yt", query: "!wow cats" });
    expect(findBangIn(table, "!yt cats !gh")).toMatchObject({ trigger: "yt", query: "cats !gh" });
  });

  test("returns null for unknown triggers or non-word-boundary exclamation marks", () => {
    expect(findBangIn(table, "!doesnotexist query")).toBeNull();
    expect(findBangIn(table, "hello!yt world")).toBeNull();
    expect(findBangIn(table, "plain query")).toBeNull();
  });
});
