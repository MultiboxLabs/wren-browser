// Bangs: "!yt lofi beats" searches YouTube, "!gh" goes to GitHub. The list
// (data/bangs.json, from scripts/sync-bangs.ts) is nearly a megabyte, so a
// window's page loads it only once a "!" is typed in its omnibox, and keeps
// only the table it builds from it: fetched as a file, not imported as a
// module, the list itself is let go once read.

import bangsFile from "@/data/bangs.json?url";

/** A bang typed in the field, and where it goes. */
export type BangMatch = {
  /** The bang as typed, without its "!". */
  trigger: string;
  /** The site's name: "YouTube". */
  name: string;
  /** Its search for `query`, or its home page if there is none. */
  url: string;
  /** What was typed besides the bang. */
  query: string;
  /** All that was typed, bang included. */
  text: string;
};

type Bang = { name: string; url: string };

let bangs: Map<string, Bang> | null = null;
let loading: Promise<void> | null = null;

/** Loads the list; the same promise every time. */
export function loadBangs() {
  loading ??= fetch(bangsFile)
    .then((response) => response.json() as Promise<string[][]>)
    .then((rows) => {
      const table = new Map<string, Bang>();
      for (const [name, url, ...triggers] of rows) {
        const bang = { name, url };
        for (const trigger of triggers) table.set(trigger, bang);
      }
      bangs = table;
    });
  return loading;
}

/**
 * The bang in `text`: the first word that starts with "!" and names one,
 * anywhere in it, as DuckDuckGo's do. null while the list is loading, or if
 * there is none.
 */
export function findBang(text: string): BangMatch | null {
  if (!bangs) return null;
  const match = /(^|\s)!(\S+)/.exec(text);
  const found = match && bangs.get(match[2].toLowerCase());
  if (!match || !found) return null;
  const query = text.replace(/(^|\s)!\S+\s*/, "$1").trim();
  // "/" stays as it is, for the sites whose searches are paths.
  const url = query
    ? found.url.replace("{{{s}}}", encodeURIComponent(query).replace(/%2F/g, "/"))
    : new URL(found.url).origin;
  return { trigger: match[2], name: found.name, url, query, text };
}
