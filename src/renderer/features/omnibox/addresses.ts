// The omnibox's addresses, with Chromium's pages on the app's scheme: the field
// and the list show `wren://` where Chromium says `chrome://`.

import type { OmniboxQuery, Suggestions } from "@/ipc";
import { engineUrl, shownUrl } from "@/utils/url";

/** Chromium's suggestions, as the page shows them. */
export const shownSuggestions = (suggestions: Suggestions): Suggestions => ({
  ...suggestions,
  suggestions: suggestions.suggestions.map((suggestion) => ({
    ...suggestion,
    contents: shownUrl(suggestion.contents),
    fill: shownUrl(suggestion.fill)
  }))
});

/** What the field asks suggestions for, as Chromium knows it. */
export function engineQuery(query: OmniboxQuery): OmniboxQuery {
  const text = engineUrl(query.text);
  // The caret keeps its place in the text, whose scheme is longer.
  const longer = text.length - query.text.length;
  return { ...query, text, cursor: query.cursor > "wren".length ? query.cursor + longer : query.cursor };
}
