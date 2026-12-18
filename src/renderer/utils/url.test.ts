import { describe, expect, test } from "bun:test";
import { address, enginePage, engineUrl, host, isNewTab, linkAddress, ownPage, shownUrl } from "./url";

describe("url helpers", () => {
  test("shownUrl rewrites chrome:// to wren:// and leaves other schemes alone", () => {
    expect(shownUrl("chrome://settings/privacy")).toBe("wren://settings/privacy");
    expect(shownUrl("https://wrenbrowser.com")).toBe("https://wrenbrowser.com");
    expect(shownUrl("wren://migrate")).toBe("wren://migrate");
  });

  test("engineUrl maps unknown wren:// pages to chrome:// and preserves app-served pages", () => {
    const pages = ["ui", "settings", "migrate", "game"];
    expect(engineUrl("wren://history", pages)).toBe("chrome://history");
    expect(engineUrl("WREN://extensions/shortcuts", pages)).toBe("chrome://extensions/shortcuts");
    expect(engineUrl("wren://settings", pages)).toBe("wren://settings");
    expect(engineUrl("wren://migrate?from=safari#top", pages)).toBe("wren://migrate?from=safari#top");
    expect(engineUrl("https://example.com", pages)).toBe("https://example.com");
  });

  test("enginePage and ownPage extract hosts only for their schemes", () => {
    expect(enginePage("chrome://settings/privacy")).toBe("settings");
    expect(enginePage("wren://settings")).toBeNull();
    expect(ownPage("wren://migrate/step")).toBe("migrate");
    expect(ownPage("chrome://migrate")).toBeNull();
  });

  test("host returns host including port or falls back to raw input", () => {
    expect(host("https://example.com:8080/path")).toBe("example.com:8080");
    expect(host("about:blank")).toBe("about:blank");
    expect(host("not a url")).toBe("not a url");
  });

  test("address shows host for web URLs and scheme+host for internal pages", () => {
    expect(address("https://docs.example.com/guide")).toBe("docs.example.com");
    expect(address("http://localhost:5173/page")).toBe("localhost:5173");
    expect(address("chrome://settings/privacy")).toBe("wren://settings");
    expect(address("wren://game")).toBe("wren://game");
    expect(address("about:blank")).toBe("about:blank");
    expect(address("not-a-url")).toBe("not-a-url");
  });

  test("linkAddress strips https:// and leading www., rewrites chrome://", () => {
    expect(linkAddress("https://www.example.com/a/b")).toBe("example.com/a/b");
    expect(linkAddress("https://sub.example.com/")).toBe("sub.example.com/");
    expect(linkAddress("http://www.example.com/")).toBe("http://www.example.com/");
    expect(linkAddress("chrome://flags")).toBe("wren://flags");
  });

  test("isNewTab matches empty string and chrome://newtab variants", () => {
    expect(isNewTab("")).toBe(true);
    expect(isNewTab("chrome://newtab")).toBe(true);
    expect(isNewTab("chrome://newtab/")).toBe(true);
    expect(isNewTab("https://example.com")).toBe(false);
  });
});
