// The omnibox's calls, with Chromium's pages on the app's scheme: the pages show
// `wren://` where Chromium says `chrome://`.

import { engineUrl, shownUrl } from "@/utils/url";
import { omnibox as calls, type OmniboxQuery, type Suggestions } from "./client";

/** Chromium's pages show on the app's scheme, as typed text goes to Chromium with theirs. */
const shown = (suggestions: Suggestions): Suggestions => ({
  ...suggestions,
  suggestions: suggestions.suggestions.map((suggestion) => ({
    ...suggestion,
    contents: shownUrl(suggestion.contents),
    fill: shownUrl(suggestion.fill)
  }))
});

export const omnibox = {
  ...calls,
  /** The active tab's address to edit, or "" on a page with none to show. */
  location: () => calls.location().then(shownUrl),
  /** Asks for suggestions, answered with those Chromium has at once (null without a Browser); `onSuggestions` brings the rest. */
  query: (query: OmniboxQuery) => {
    const text = engineUrl(query.text);
    // The caret keeps its place in the text, whose scheme is longer.
    const cursor =
      query.cursor + (text.length - query.text.length > 0 && query.cursor > 4 ? text.length - query.text.length : 0);
    return calls.query({ ...query, text, cursor }).then((suggestions) => suggestions && shown(suggestions));
  },
  /** More of Chromium's suggestions for the query, or an icon of one. Nothing is heard once the omnibox stops. */
  onSuggestions: (listener: (suggestions: Suggestions) => void) =>
    calls.onSuggestions((suggestions) => listener(shown(suggestions)))
};
