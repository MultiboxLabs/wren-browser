// What the window's tabs play, as the app last said.

import { media, type TabMedia } from "@/ipc";
import { appValue, useKept } from "./app-value";

/** What a tab plays, and when the page heard so, by `performance.now()`: where its position moves on from. */
export type HeardMedia = TabMedia & { heardAt: number };

const heardNow = (list: TabMedia[]): HeardMedia[] => {
  const heardAt = performance.now();
  return list.map((each) => ({ ...each, heardAt }));
};

const heard = appValue<HeardMedia[]>({
  ask: () => media.state().then(heardNow),
  listen: (listener) => media.onState((list) => listener(heardNow(list))),
  initial: []
});
// From the start, not from when the player first shows, so a card knows when
// its media was heard.
heard.start();

export const useHeardMedia = () => useKept(heard);
