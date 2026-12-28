// Bangs: "!yt lofi beats" searches YouTube, "!gh" goes to GitHub. The list
// (data/bangs.json, from scripts/generate/sync-bangs.ts) is nearly a megabyte,
// so a window's page loads it only once a "!" is typed in its omnibox, and
// keeps only the table it builds from it: fetched as a file, not imported as a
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

export type Bang = { name: string; url: string };

let bangs: Map<string, Bang> | null = null;
let loading: Promise<void> | null = null;

/** Builds a trigger lookup table from raw `[name, url, ...triggers]` rows. */
export function buildBangTable(rows: readonly (readonly string[])[]): Map<string, Bang> {
  const table = new Map<string, Bang>();
  for (const [name, url, ...triggers] of rows) {
    const bang = { name, url };
    for (const trigger of triggers) table.set(trigger, bang);
  }
  return table;
}

/** Loads the list; the same promise every time, unless it failed, and is tried again. */
export function loadBangs() {
  loading ??= fetch(bangsFile)
    .then((response) => response.json() as Promise<string[][]>)
    .then((rows) => {
      bangs = buildBangTable(rows);
    })
    .catch((error) => {
      loading = null;
      throw error;
    });
  return loading;
}

/** Finds the first matching bang in `text` using `table`, or null if none matches. */
export function findBangIn(table: ReadonlyMap<string, Bang>, text: string): BangMatch | null {
  const match = /(^|\s)!(\S+)/.exec(text);
  const found = match && table.get(match[2].toLowerCase());
  if (!match || !found) return null;
  const query = text.replace(/(^|\s)!\S+\s*/, "$1").trim();
  // "/" stays as it is, for the sites whose searches are paths.
  const url = query
    ? found.url.replace("{{{s}}}", encodeURIComponent(query).replace(/%2F/g, "/"))
    : new URL(found.url).origin;
  return { trigger: match[2], name: found.name, url, query, text };
}

/**
 * The bang in `text`: the first word that starts with "!" and names one,
 * anywhere in it, as DuckDuckGo's do. null while the list is loading, or if
 * there is none.
 */
export function findBang(text: string): BangMatch | null {
  return bangs ? findBangIn(bangs, text) : null;
}
