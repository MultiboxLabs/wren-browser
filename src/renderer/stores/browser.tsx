// The tabs of the window's Browser, as the app last said, for every part of
// the window that shows them (tabs.ts keeps every Browser's). What else the
// app says of it is in page.ts, and its find in find.tsx. The sidebar draws
// each space's content with that space's Browser (`BrowserOfSpace`).
//
// The tabs' context says only where they are read, which stays the same:
// what shows them reads the store itself, so a tab's change changes no
// context, and React need not look through the window for what reads one.
// What draws the list or one tab reads the Browser's shape (`useTabShape`)
// and each tab on its own (`useTab`), so a tab's change draws only what
// shows that tab. A row reads whether one of its tabs is the selected one
// (`useSelected`), so a selection draws the two rows it changes, and
// whether its tabs are marked (`useMarked`). `useBrowser` gives every tab
// whole, for what shows them all, and draws again for any tab's change.

import {
  createContext,
  type ReactNode,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  useSyncExternalStore
} from "react";
import type { BrowserTab, Peek, PinLink, TabGroup, TabSplit } from "@/ipc";
import { updateCommitted, updateRendering } from "@/perf/measure";
import { FindProvider } from "./find";
import { useProvided } from "./provided";
import { type BrowserShape, type Key, type SpaceTabs, type TabShape, TabsStore } from "./tabs";

export type { BrowserShape, TabShape };

/** A Browser's tabs, as the app last said. */
type BrowserState = {
  /**
   * The Browser's ID, which names its side panel's element. Null until the
   * window has its Browser, and outside the app (Vite in a browser).
   */
  id: number | null;
  /** The space its tabs are of, as the app said with them; null until they are said. */
  space: number | null;
  /** Whether its tabs have been said; until then it has none to show. */
  ready: boolean;
  /** Its tabs, in its order. */
  tabs: BrowserTab[];
  /**
   * The tabs the sidebar's list shows, in its order: those the app says are
   * listed (`BrowserTab.role`, the app's `tabs::listed`). The list's indices
   * are among these.
   */
  listed: BrowserTab[];
  groups: TabGroup[];
  splits: TabSplit[];
  /** The pins open in the Browser, each with its tabs. */
  links: PinLink[];
  /** The peeks in front of its tabs. */
  peeks: Peek[];
  /** The active tab, and its ID. */
  current?: BrowserTab;
  active: number | null;
  /** The tab whose page has the whole window, if one has. */
  fullScreen?: BrowserTab;
};

/** Where the tabs under it are read: the store, how to read them, and which space's they are. */
type TabSource = { store: TabsStore; read: () => SpaceTabs | undefined; space: Key };

const SourceContext = createContext<TabSource | null>(null);
const TabsContext = createContext<TabsStore | null>(null);
const useSource = () => useProvided(SourceContext, "a BrowserProvider");
const useTabsStore = () => useProvided(TabsContext, "a BrowserProvider");

// What a Browser has while it has none: one array, so its state is the same
// each time.
const none: never[] = [];

/** A Browser's state from its tabs: none, and not ready, while they are not said. */
function ofTabs(space: number | null, tabs: SpaceTabs | undefined): BrowserState {
  const said = tabs?.said;
  return {
    id: said?.browser ?? null,
    space: said?.space ?? space,
    ready: !!said,
    tabs: tabs?.tabs ?? none,
    listed: tabs?.listed ?? none,
    groups: said?.groups ?? none,
    splits: said?.splits ?? none,
    links: said?.links ?? none,
    peeks: said?.peeks ?? none,
    current: tabs?.current,
    active: tabs?.shape.active ?? null,
    fullScreen: tabs?.fullScreen
  };
}

/** The shape of a Browser whose tabs are not said. */
const noShape = (space: Key): BrowserShape => ({
  id: null,
  space,
  ready: false,
  listed: none,
  rows: none,
  groups: none,
  splits: none,
  links: none,
  peeks: none,
  active: null,
  selected: null,
  fullScreen: null
});

/** Says to what is under it where a Browser's tabs are read: from `read`, of `space`. */
function TabsOf({
  store,
  read,
  space,
  children
}: {
  store: TabsStore;
  read: () => SpaceTabs | undefined;
  space: Key;
  children: ReactNode;
}) {
  return <SourceContext value={{ store, read, space }}>{children}</SourceContext>;
}

/**
 * Drawn again with each change to the window's tabs, around what shows
 * them, so that a performance run times how long the app's word on them
 * takes to show: from as it starts to draw to once what is under it has
 * drawn.
 */
function TimesUpdates({ store, children }: { store: TabsStore; children: ReactNode }) {
  updateRendering();
  useLayoutEffect(() => updateCommitted());
  useSyncExternalStore(store.subscribe, store.window);
  return children;
}

export function BrowserProvider({ children }: { children: ReactNode }) {
  const [store] = useState(() => new TabsStore());
  useEffect(() => store.follow(), []);
  return (
    <TabsContext value={store}>
      <TimesUpdates store={store}>
        <TabsOf store={store} read={store.window} space={null}>
          <FindProvider>{children}</FindProvider>
        </TabsOf>
      </TimesUpdates>
    </TabsContext>
  );
}

/**
 * The Browser of one space, for what draws that space's content: its own
 * tabs, whichever space the window is on, and none, not ready, until they
 * are said.
 */
export function BrowserOfSpace({ space, children }: { space: number; children: ReactNode }) {
  const store = useTabsStore();
  return (
    <TabsOf store={store} read={() => store.get(space)} space={space}>
      {children}
    </TabsOf>
  );
}

/**
 * The window's Browser, from the BrowserProvider around it, or the space's,
 * under a `BrowserOfSpace`, with every tab whole: what reads it draws again
 * for any tab's change. What draws one tab reads it with `useTab`.
 */
export function useBrowser(): BrowserState {
  const { store, read, space } = useSource();
  return ofTabs(space, useSyncExternalStore(store.subscribe, read));
}

/** The Browser's shape, as `useBrowser`'s Browser: the same while only its tabs' titles and states change. */
export function useTabShape(): BrowserShape {
  const { store, read, space } = useSource();
  return useSyncExternalStore(store.subscribe, () => read()?.shape) ?? noShape(space);
}

/**
 * Reads the Browser's space, tabs, active tab, groups and peeks, as
 * `useBrowser`'s Browser, as they are when it is called: for a handler, as what calls it
 * doesn't draw again as they change.
 */
export function useReadTabs() {
  const { read } = useSource();
  return () => {
    const tabs = read();
    return {
      space: tabs?.said.space ?? null,
      tabs: tabs?.tabs ?? none,
      active: tabs?.shape.active ?? null,
      groups: tabs?.said.groups ?? none,
      peeks: tabs?.said.peeks ?? none
    };
  };
}

/**
 * Tab `id` of the Browser, as `useBrowser`'s Browser, or of the Browser of
 * `space` if one is given, drawn again only as it changes; none for no ID.
 * A tab that goes is kept as it was last, for a row that leaves to draw it
 * as it does.
 */
export function useTab(id: number | null | undefined, space?: number | null) {
  const { store, read: readOwn } = useSource();
  const read = space == null ? readOwn : () => store.get(space);
  // The tab as it was last read, kept as the store is read: kept as state,
  // it would be set as the row draws, and each change would draw it twice.
  const last = useRef<{ id?: number | null; tab?: BrowserTab }>({});
  return useSyncExternalStore(
    (listener) => (id == null ? () => {} : store.subscribeTab(id, listener)),
    () => {
      const tab = id == null ? undefined : read()?.byId.get(id);
      if (!tab) return last.current.id === id ? last.current.tab : undefined;
      last.current = { id, tab };
      return tab;
    }
  );
}

/** Tab `id` of any of the window's Browsers, drawn again only as it changes; none once it closes. */
export function useWindowTab(id: number) {
  const store = useTabsStore();
  return useSyncExternalStore(
    (listener) => store.subscribeTab(id, listener),
    () => store.tab(id)
  );
}

/**
 * The peek in front of one of `tabs`, a row's, as `useTab` reads the tab of
 * a Browser; drawn again only as that changes.
 */
export function usePeekOf(tabs: readonly number[], space?: number | null) {
  const { store, read: readOwn } = useSource();
  const read = space == null ? readOwn : () => store.get(space);
  return useSyncExternalStore(
    store.subscribePeeks,
    () => read()?.shape.peeks.find((peek) => tabs.includes(peek.behind))?.tab
  );
}

/**
 * The tab the Browser's sidebar draws selected, as `useBrowser`'s Browser,
 * if it is one of `tabs`: its active tab, unless none is drawn selected
 * (`useNoneSelected`). What reads it is drawn again only as one of `tabs`
 * becomes the selected one or stops being it.
 */
export function useSelected(tabs: readonly number[]) {
  const { store, read } = useSource();
  return useSyncExternalStore(
    (listener) => store.subscribeSelected(tabs, listener),
    () => {
      const selected = store.selected(read());
      return selected !== null && tabs.includes(selected) ? selected : undefined;
    }
  );
}

/**
 * While `none`, no tab is drawn selected in any space: the omnibox for a new
 * tab is open, and the New Tab row is the selected one. Said before the
 * frame that shows it, so the row and the tab change together.
 */
export function useNoneSelected(none: boolean) {
  const store = useTabsStore();
  useLayoutEffect(() => store.setNoneSelected(none), [store, none]);
}

/**
 * The pins open in each of the window's Browsers, with their spaces
 * (`TabsStore.links`), drawn again only as one changes.
 */
export function useWindowLinks() {
  const store = useTabsStore();
  return useSyncExternalStore(store.subscribe, store.links);
}

/** Whether the app has said the window's tabs: none while its space has no Browser. */
export function useHasTabs() {
  const store = useTabsStore();
  return useSyncExternalStore(store.subscribe, () => store.window() !== undefined);
}

/** Whether any tab in this window is signing in with Apple. */
export function useSigningInWithApple() {
  const store = useTabsStore();
  return useSyncExternalStore(store.subscribe, store.signingInWithApple);
}

/**
 * Every open tab's ID across the window's Browsers, sorted by ID
 * (`TabsStore.tabIds`), drawn again only as tabs open or close.
 */
export function useWindowTabIds() {
  const store = useTabsStore();
  return useSyncExternalStore(store.subscribe, store.tabIds);
}

/**
 * Every split across the window's Browsers (`TabsStore.splits`), drawn
 * again only as one changes.
 */
export function useWindowSplits() {
  const store = useTabsStore();
  return useSyncExternalStore(store.subscribe, store.splits);
}

/**
 * Every peek across the window's Browsers (`TabsStore.peeks`), drawn again
 * only as one changes.
 */
export function useWindowPeeks() {
  const store = useTabsStore();
  return useSyncExternalStore(store.subscribe, store.peeks);
}

/**
 * Whether a row is marked, by the IDs it is held by (`markIds` in
 * features/sidebar/items.ts). What reads it is drawn again only as that changes.
 */
export function useMarked(ids: readonly string[]) {
  const { marks } = useTabsStore();
  return useSyncExternalStore(
    (listener) => marks.subscribe(ids, listener),
    () => ids.some(marks.has)
  );
}

/**
 * The marks, and what reads the tab the Browser's sidebar draws selected,
 * as `useBrowser`'s Browser: for what works out which rows are marked
 * together (features/sidebar/marking.ts), in its handlers.
 */
export function useMarkSource() {
  const { store, read } = useSource();
  return { marks: store.marks, selected: () => store.selected(read()) };
}

/** Leaves nothing marked. For a handler: what calls it doesn't draw again as the marks change. */
export function useClearMarks() {
  const store = useTabsStore();
  return () => store.marks.clear();
}
