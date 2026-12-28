// What the omnibox's field holds, and how it changes as the user types, moves
// through the list and enters a search engine's keyword mode, as Chrome's
// does. field.ts keeps it, and asks Chromium for what it lists.

import type { Suggestion, Suggestions } from "@/ipc";
import type { BangMatch } from "./bangs";
import { defaultIndex, fillOf, itemsOf, type OmniboxTabs } from "./items";

/** The search engine whose chip the field shows: Chromium's keyword for it, and its name. */
export type Keyword = { keyword: string; name: string };

export type Field = {
  /** What the field opened on: the active tab's address, or "" for a new tab; null until the app says. */
  start: string | null;
  /** What the user typed, after the keyword's chip if there is one. */
  typed: string;
  /** The default suggestion's completion, shown after `typed` and selected. */
  inline: string;
  keyword: Keyword | null;
  /** The bang in `typed`. */
  bang: BangMatch | null;
  suggestions: Suggestions | null;
  /** The row Return opens, highlighted in the list. */
  selected: number;
  /** The user moved to `selected` with the keys: the field shows its text, not `typed`. */
  moved: boolean;
};

export const empty: Field = {
  start: null,
  typed: "",
  inline: "",
  keyword: null,
  bang: null,
  suggestions: null,
  selected: 0,
  moved: false
};

/** Nothing is typed: the field holds what it opened on. */
export const isIdle = (field: Field) => field.start !== null && !field.keyword && field.typed === field.start;

/** The field's list, and the row Return opens in it before the user moves. */
export function listOf(field: Field, tabs: OmniboxTabs) {
  const idle = isIdle(field);
  const items = itemsOf(field.suggestions, idle, tabs, field.keyword ? null : field.bang);
  return { items, first: defaultIndex(items, idle) };
}

/** The field as Chromium lists `suggestions` for `asked`, the text it was asked about. */
export function withSuggestions(
  field: Field,
  suggestions: Suggestions | null,
  asked: string,
  tabs: OmniboxTabs
): Field {
  const next = { ...field, suggestions };
  const { items, first } = listOf(next, tabs);
  const selected = field.moved ? Math.min(field.selected, Math.max(0, items.length - 1)) : first;
  // A completion is for the text it was asked about, and only of what was
  // typed.
  const top = items[first];
  const completes = !isIdle(next) && top?.type === "suggestion" && top.suggestion.isDefault;
  const inline = field.typed !== asked ? field.inline : completes ? top.suggestion.inline : "";
  return { ...next, selected, moved: field.moved && items.length > 0, inline };
}

/** The field as `typed` is in it, `noInline` after a deletion or a paste. */
export function withTyped(field: Field, typed: string, noInline: boolean): Field {
  // Typing what the completion says keeps the rest of it, rather than
  // waiting on Chromium for it.
  const shown = field.typed + field.inline;
  const through =
    !noInline &&
    !field.moved &&
    typed.length > field.typed.length &&
    shown.toLowerCase().startsWith(typed.toLowerCase());
  return { ...field, typed, inline: through ? shown.slice(typed.length) : "", moved: false };
}

/** The field with its completion taken as typed, as Chrome's does when the caret moves. */
export const withCompletion = (field: Field): Field => ({ ...field, typed: field.typed + field.inline, inline: "" });

/** The field as the keys move `by` rows through its list, round either end. */
export function movedBy(field: Field, by: number, tabs: OmniboxTabs): Field {
  const { items, first } = listOf(field, tabs);
  if (!items.length) return field;
  const selected = (field.selected + by + items.length) % items.length;
  // Back on the default, the field shows what was typed again.
  return { ...field, selected, moved: selected !== first };
}

/** The field with what was typed in it again, once the user had moved off it. */
export const movedBack = (field: Field, tabs: OmniboxTabs): Field => ({
  ...field,
  moved: false,
  selected: listOf(field, tabs).first
});

/** The field in the keyword mode of a suggestion's search engine; what was typed after the keyword stays. */
export const inKeyword = (field: Field, { keyword, keywordName }: Suggestion): Field => ({
  ...field,
  keyword: { keyword, name: keywordName },
  typed: field.typed.trimStart().split(/\s+/).slice(1).join(" "),
  inline: "",
  moved: false
});

/** The field out of its keyword mode, with the keyword before what was typed. */
export const outOfKeyword = (field: Field): Field => ({
  ...field,
  keyword: null,
  typed: [field.keyword?.keyword, field.typed].filter(Boolean).join(" "),
  inline: "",
  moved: false
});

/** What Ctrl-Return makes of a bare word, as Chrome's does: "www.word.com". Null if what is typed is none. */
export function completedAddress(field: Field): string | null {
  const word = field.typed.trim();
  return !field.moved && !field.keyword && /^[^\s./:]+$/.test(word) ? `www.${word}.com` : null;
}

/** What the field shows: the text of the row moved to, or what was typed and its completion. */
export function shownIn(field: Field, tabs: OmniboxTabs) {
  const item = field.moved ? listOf(field, tabs).items[field.selected] : undefined;
  return item ? fillOf(item) : field.typed + field.inline;
}
