// The omnibox's field, as Chrome's behaves (WrenOmnibox.h): it asks
// Chromium for suggestions after each edit, completes the default one inline
// after the caret, selected, moves through the list with the arrow keys
// putting each row's text in the field, brings back what was typed on
// Escape, and enters a search engine's keyword mode on Tab. What it holds,
// and how that changes, is field-state.ts's; asking Chromium,
// use-suggestions.ts's; and what it lists and what choosing a row does,
// items.ts's.

import {
  type ChangeEvent,
  type KeyboardEvent,
  type RefObject,
  useEffect,
  useLayoutEffect,
  useRef,
  useState
} from "react";
import { type OmniboxTarget, omnibox } from "@/ipc";
import { logFailure, logFailureThen } from "@/utils/log";
import { isMac } from "@/utils/platform";
import { shownUrl } from "@/utils/url";
import { findBang, loadBangs } from "./bangs";
import {
  completedAddress,
  empty,
  type Field,
  inKeyword,
  isIdle,
  listOf,
  movedBack,
  movedBy,
  outOfKeyword,
  shownIn,
  withCompletion,
  withSuggestions,
  withTyped
} from "./field-state";
import {
  deleteItem,
  type OmniboxItem,
  type OmniboxTabs,
  type OpenHow,
  isDeletable,
  openHowOf,
  howOpens,
  openItem
} from "./items";
import { type Query, useSuggestions } from "./use-suggestions";

/**
 * Shows `text` in the field, what follows `typed`, the completion, selected
 * after the caret, so typing replaces it. The text is put in first: as a
 * letter of the completion is typed, the field is to show what it did before,
 * and React would put that back only after this.
 */
function showCompletion(input: HTMLInputElement, text: string, typed: number) {
  if (input.value !== text) input.value = text;
  input.setSelectionRange(typed, text.length, "backward");
}

/**
 * The field's state and handlers. `onDone` is called once what was chosen
 * is open (`opened`), or the omnibox closed without it, its tab given the
 * keyboard back by then. `stays`: what was chosen opens with the omnibox
 * left open for another choice, and `onDone` is called only as it closes.
 */
export function useOmniboxField(
  target: OmniboxTarget,
  input: RefObject<HTMLInputElement | null>,
  tabs: OmniboxTabs,
  stays: boolean,
  onDone: (opened: boolean) => void
) {
  const [field, setField] = useState<Field>(empty);
  // Read by the handlers, and by answers as they come, as they are now, not
  // as they were at their render.
  const latest = useRef(field);
  const latestTabs = useRef(tabs);
  useLayoutEffect(() => {
    latestTabs.current = tabs;
  });
  const update = (change: (field: Field) => Field) => {
    latest.current = change(latest.current);
    setField(latest.current);
  };
  const { items } = listOf(field, tabs);

  const chromium = useSuggestions((suggestions, asked) =>
    update((field) => withSuggestions(field, suggestions, asked, latestTabs.current))
  );
  // Asks about what is typed.
  const ask = (how: Omit<Query, "text" | "keyword"> = {}) => {
    // A bang is found at once, or when the list has loaded.
    const setBang = () => update((field) => ({ ...field, bang: findBang(field.typed) }));
    setBang();
    const { typed, keyword } = latest.current;
    if (typed.includes("!")) loadBangs().then(setBang, () => {});
    chromium.ask({ text: typed, keyword: keyword?.keyword ?? null, ...how });
  };

  // Opens on the active tab's address, all of it selected, or empty for a
  // new tab; and lists what Chromium has for that.
  const ready = field.start !== null;
  useEffect(() => {
    const location = target === "current" ? omnibox.location().then(shownUrl) : Promise.resolve("");
    location.then(
      (typed) => {
        update(() => ({ ...empty, start: typed, typed }));
        ask({ onFocus: true });
      },
      () => update(() => ({ ...empty, start: "" }))
    );
  }, []);
  useLayoutEffect(() => {
    if (ready) input.current?.select();
  }, [ready]);
  // The field has the keyboard once what opened it is done: a press on the
  // New Tab row opens it, then focuses the row as the mouse goes down.
  useEffect(() => {
    const frame = requestAnimationFrame(() => {
      if (document.activeElement !== input.current) input.current?.select();
    });
    return () => cancelAnimationFrame(frame);
  }, []);

  const value = shownIn(field, tabs);
  useLayoutEffect(() => {
    if (input.current && field.inline && !field.moved) showCompletion(input.current, value, field.typed.length);
  }, [value, field.inline, field.moved]);

  const done = useRef(false);
  const close = () => {
    if (done.current) return;
    done.current = true;
    const closed = () => onDone(false);
    omnibox.close().then(closed, logFailureThen(closed));
  };
  const open = async (index: number | null, asked: OpenHow = "default") => {
    if (done.current) return;
    // Return as soon as the text is typed opens what Chromium suggests for
    // it, not for what was there before.
    await chromium.settled();
    const field = latest.current;
    const { items, first } = listOf(field, latestTabs.current);
    const item = items[index ?? (field.moved ? field.selected : first)];
    if (!item || done.current) return;
    const how = howOpens(item, asked);
    if (how === "background-tab" || stays) {
      // The omnibox stays as it is, for the next one; Chromium's list is
      // spent by this one, so it is asked again.
      openItem(item, field.suggestions?.result, target, how).then(
        () => ask({ noInline: true, onFocus: isIdle(latest.current) }),
        logFailure
      );
      return;
    }
    done.current = true;
    const opened = () => onDone(true);
    openItem(item, field.suggestions?.result, target, how).then(opened, logFailureThen(opened));
  };

  // The row as it was drawn, with the set it was drawn from: a click as the
  // list changes is refused, rather than deleting what took the row's place.
  const remove = (item: OmniboxItem) => {
    deleteItem(item, field.suggestions?.result).catch(logFailure);
  };

  const onChange = (event: ChangeEvent<HTMLInputElement>) => {
    const typed = event.target.value;
    const kind = (event.nativeEvent as InputEvent).inputType ?? "";
    // As Chrome's: no completion after a deletion or a paste.
    const noInline = kind.startsWith("delete") || kind === "insertFromPaste" || kind === "insertFromDrop";
    update((field) => withTyped(field, typed, noInline));
    // An emptied field lists what an empty one does.
    ask({ cursor: event.target.selectionStart ?? typed.length, noInline, onFocus: typed === "" });
  };

  const move = (by: number) => update((field) => movedBy(field, by, latestTabs.current));

  // Escape brings back what was typed, if the user moved off it; then it
  // closes.
  const revert = () => {
    if (!latest.current.moved) return close();
    update((field) => movedBack(field, latestTabs.current));
  };

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.nativeEvent.isComposing) return;
    const { suggestions, selected, keyword, inline, moved } = latest.current;
    const item = listOf(latest.current, latestTabs.current).items[selected];
    const suggestion = item?.type === "suggestion" ? item.suggestion : undefined;
    const element = event.currentTarget;
    const atStart = element.selectionStart === 0 && element.selectionEnd === 0;
    const key = event.key;
    const mac = isMac();
    const ctrl = event.ctrlKey && !event.metaKey && !event.altKey;
    if (key === "ArrowDown" || key === "ArrowUp" || (mac && ctrl && (key === "n" || key === "p"))) {
      event.preventDefault();
      move(key === "ArrowUp" || key === "p" ? -1 : 1);
    } else if (key === "Tab") {
      event.preventDefault();
      // On a suggestion with a keyword, into its search engine's keyword mode.
      if (!event.shiftKey && !keyword && suggestion?.keyword) {
        update((field) => inKeyword(field, suggestion));
        ask({ noInline: true });
      } else move(event.shiftKey ? -1 : 1);
    } else if (key === "Enter") {
      event.preventDefault();
      // Ctrl-Return completes a bare word to "www.word.com", as Chrome's does.
      const address = ctrl ? completedAddress(latest.current) : null;
      if (address) {
        update((field) => withTyped(field, address, true));
        ask({ noInline: true });
      }
      open(null, address && !event.shiftKey ? "default" : openHowOf(event));
    } else if (key === "Escape") {
      event.preventDefault();
      revert();
    } else if ((key === "Backspace" || key === "Delete") && event.shiftKey && moved && item && isDeletable(item)) {
      // Shift-Delete removes the selected suggestion, as Chrome's does.
      event.preventDefault();
      deleteItem(item, suggestions?.result).catch(logFailure);
    } else if (key === "Backspace" && keyword && atStart) {
      // At the field's start, it takes the chip off, back to its keyword.
      event.preventDefault();
      update(outOfKeyword);
      ask({ noInline: true });
    } else if (inline && ["ArrowRight", "ArrowLeft", "End", "Home"].includes(key)) {
      // Moving the caret takes the completion as typed, as Chrome's does.
      update(withCompletion);
    }
  };

  return {
    field,
    items,
    value,
    ready,
    /** The field holds what it opened on, untouched: the tab's address, for ⌘L. */
    untouched: ready && !field.moved && isIdle(field),
    onChange,
    onKeyDown,
    open,
    remove,
    close
  };
}
