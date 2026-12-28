// Asks Chromium for the omnibox's suggestions, and hears those it finds later.

import { useEffect, useEffectEvent, useRef } from "react";
import { omnibox, type Suggestions } from "@/ipc";
import { logFailure } from "@/utils/log";
import { engineQuery, shownSuggestions } from "./addresses";

/** A query: its text, and how it is asked. */
export type Query = {
  text: string;
  /** Chromium's keyword for the search engine to ask, in keyword mode. */
  keyword: string | null;
  /** The caret, in UTF-16 units; the end by default. */
  cursor?: number;
  /** Do not complete inline: the user deleted or pasted. */
  noInline?: boolean;
  /** The field has just opened, or was emptied: what Chromium lists for an untouched field. */
  onFocus?: boolean;
};

/**
 * `ask` asks Chromium, and `take` is given what it answers, and what it finds
 * later, with the text that was asked about; `settled` waits for the answer
 * to the last query.
 */
export function useSuggestions(take: (suggestions: Suggestions | null, asked: string) => void) {
  // Each query's answer, and Chromium's later suggestions for it. While a
  // query is on its way, a message about the last one says nothing of the
  // text now in the field.
  const asked = useRef({ query: 0, text: "" });
  const answered = useRef(0);
  const pending = useRef<Promise<void>>(Promise.resolve());
  const heard = useEffectEvent((suggestions: Suggestions) => {
    if (answered.current === asked.current.query) take(shownSuggestions(suggestions), asked.current.text);
  });
  useEffect(() => omnibox.onSuggestions(heard), []);
  const ask = ({ text, keyword, cursor, noInline = false, onFocus = false }: Query) => {
    const query = asked.current.query + 1;
    asked.current = { query, text };
    pending.current = omnibox
      .query(engineQuery({ text, cursor: cursor ?? text.length, keyword, noInline, onFocus }))
      .then((suggestions) => {
        if (query !== asked.current.query) return;
        answered.current = query;
        take(suggestions && shownSuggestions(suggestions), text);
      }, logFailure);
  };
  return { ask, settled: () => pending.current };
}
