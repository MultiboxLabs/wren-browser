import { Omnibox } from "./omnibox";
import type { OmniboxState } from "./shown";

/** The omnibox the window shows, if one is open (shown.ts), each opening afresh. */
export function WindowOmnibox({ omnibox: { shown, done } }: { omnibox: OmniboxState }) {
  if (!shown) return null;
  return <Omnibox key={shown.key} target={shown.target} place={shown.place} onDone={done} />;
}
