import { engineUrl, shownUrl } from "@/utils/url";
import type {
  OmniboxBangDisposition,
  OmniboxChosen,
  OmniboxDisposition,
  OmniboxKind,
  OmniboxNavigate,
  OmniboxOpen,
  OmniboxQuery,
  OmniboxShow,
  OmniboxSuggestion,
  OmniboxSuggestions,
  OmniboxTarget
} from "./types.generated";

/** What a suggestion is, as Chromium sorts them; each without a favicon draws its own icon. */
export type SuggestionKind = OmniboxKind;

/** A suggestion, its text as Chromium's list has it. */
export type Suggestion = OmniboxSuggestion;

/** Chromium's suggestions for the text last asked about. */
export type Suggestions = OmniboxSuggestions;

export type { OmniboxQuery, OmniboxTarget };

/** How a suggestion opens: in the active tab, a new one (shown, or behind the active one), a new window, or by switching to the tab that has it. */
export type OpenDisposition = OmniboxDisposition;

/** How a bang opens: in the active tab, or a new one (shown, or behind the active one). */
export type BangDisposition = OmniboxBangDisposition;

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
  /** The active tab's address to edit, or "" on a page with none to show. */
  location: () => wren.invoke<string>("omnibox.location").then(shownUrl),
  /** Asks for suggestions, answered with those Chromium has at once (null without a Browser); `onSuggestions` brings the rest. */
  query: (query: OmniboxQuery) => {
    const text = engineUrl(query.text);
    // The caret keeps its place in the text, whose scheme is longer.
    const cursor =
      query.cursor + (text.length - query.text.length > 0 && query.cursor > 4 ? text.length - query.text.length : 0);
    return wren
      .invoke<Suggestions | null>("omnibox.query", { ...query, text, cursor } satisfies OmniboxQuery)
      .then((suggestions) => suggestions && shown(suggestions));
  },
  /** More of Chromium's suggestions for the query, or an icon of one. Nothing is heard once the omnibox stops. */
  onSuggestions: (listener: (suggestions: Suggestions) => void) =>
    wren.on<Suggestions>("omnibox.suggestions", (suggestions) => listener(shown(suggestions))),
  /** Opens a suggestion as Chrome does, so history and search engines learn from it, and ends the query. */
  open: (result: string, index: number, disposition: OpenDisposition) =>
    wren.invoke<null>("omnibox.open", { result, index, disposition } satisfies OmniboxOpen),
  /** Opens a bang's address, ending the query as `open` does, unless it opens behind the active tab. */
  navigate: (url: string, disposition: BangDisposition) =>
    wren.invoke<null>("omnibox.navigate", { url, disposition } satisfies OmniboxNavigate),
  delete: (result: string, index: number) =>
    wren.invoke<null>("omnibox.delete", { result, index } satisfies OmniboxChosen),
  /** Ends the query, and gives the active tab's page the keyboard back. */
  close: () => wren.invoke<null>("omnibox.close"),
  /** Makes sure the window's space has a Browser to ask, making it one with no tab yet; settled once it has. */
  prepare: () => wren.invoke<null>("omnibox.prepare"),
  /** Which omnibox the page shows, if one: ⌘W closes the one for a new tab rather than a tab. */
  shown: (target: OmniboxTarget | null) => wren.invoke<null>("omnibox.shown", target),
  /** The app closes the omnibox: ⌘W with the one for a new tab open. */
  onHide: (listener: () => void) => wren.on<null>("omnibox.hide", listener),
  /**
   * The omnibox for `target`: New Tab and Open Command Bar from the main menu,
   * which close it instead if that one is open (`toggles`).
   */
  onShow: (listener: (show: OmniboxShow) => void) => wren.on<OmniboxShow>("omnibox.show", listener)
};
