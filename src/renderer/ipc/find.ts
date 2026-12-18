import type { FindBar, FindEnd, FindShown, FindStep } from "./types.generated";

export type { FindBar, FindShown };

export const find = {
  /** Null while no find is open; Chromium decides when one opens, and when it ends. */
  state: () => wren.invoke<FindBar | null>("find.state"),
  onState: (listener: (bar: FindBar | null) => void) => wren.on<FindBar | null>("find.state", listener),
  /** A find opened (⌘F, Find Next), or was asked for again while open. Heard before "find.state" has the bar. */
  onShow: (listener: (shown: FindShown) => void) => wren.on<FindShown>("find.show", listener),
  /** As typing in Chrome's bar: its matches are counted and highlighted, and the first after the current one becomes current. "" clears them. */
  set: (text: string) => wren.invoke<null>("find.set", text),
  /** To the next match or the previous one, wrapping at the ends. */
  step: (backwards: boolean) => wren.invoke<null>("find.step", { backwards } satisfies FindStep),
  /** Ends the find, the current match left selected; `activate` clicks it, a link, as Control-Return does. */
  end: (activate = false) => wren.invoke<null>("find.end", { activate } satisfies FindEnd)
};
