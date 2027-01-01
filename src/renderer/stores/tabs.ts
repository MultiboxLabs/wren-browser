// The tabs of every Browser the window has open, each under its space, as
// the app last said (`BrowserTabs`). The window's own are the last said to be
// in front (stores/browser.tsx); the rest are there before the sidebar draws
// their spaces beside the window's, so it never waits for them.
//
// What reads one tab hears only that tab's changes (`subscribeTab`), and
// the list reads each space's shape, which a tab's title or state leaves as
// it was, so a change to one tab draws that tab's row and nothing else. A
// row hears of the selection only as one of its own tabs is selected or no
// longer is (`subscribeSelected`), so selecting a tab draws two rows.
//
// The store also holds what is marked in the sidebar (marks.ts).

import {
  type ActiveChanged,
  type BrowserTab,
  type BrowserTabs,
  hasApp,
  type Peek,
  type PinLink,
  type TabGroup,
  tabs,
  type TabsChanged,
  type TabSplit
} from "@/ipc";
import { updateReceived } from "@/perf/measure";
import { logFailure } from "@/utils/log";
import { sameItems, settle, settleSome } from "@/utils/settle";
import { Marks } from "./marks";
import { rowsOf, settleRows, type TabRow } from "./rows";

/** A tab of the sidebar's list, as far as where its row goes. */
export type TabShape = { id: number; group: string | null; split: string | null };

/**
 * What the sidebar's list and the window draw of a Browser beside its tabs'
 * titles and states: which tabs there are, where, and which is active. The
 * same object while those stay the same.
 */
export type BrowserShape = {
  /**
   * The Browser's ID, which names its side panel's element. Null until the
   * window has its Browser, and outside the app (Vite in a browser).
   */
  id: number | null;
  /** The space its tabs are of, as the app said with them; null until they are said. */
  space: number | null;
  /** Whether its tabs have been said; until then it has none to show. */
  ready: boolean;
  /**
   * The tabs the sidebar's list shows, in its order: those the app says are
   * listed (`BrowserTab.role`, the app's `tabs::listed`). The list's indices
   * are among these.
   */
  listed: TabShape[];
  /** Its tabs by their rows, for a window laid out as a stack. */
  rows: TabRow[];
  groups: TabGroup[];
  splits: TabSplit[];
  /** The pins open in the Browser, each with its tabs. */
  links: PinLink[];
  /** The peeks in front of its tabs. */
  peeks: Peek[];
  /** The active tab's ID, unless it is the hidden New Tab page: the window then shows the space empty, beside other tabs or not. */
  active: number | null;
  /**
   * The ID of the tab its sidebar draws selected: the active one, or, while
   * that is a peek, the tab behind it, whose row the peek's favicon is on.
   */
  selected: number | null;
  /** The ID of the tab whose page has the whole window, if one has. */
  fullScreen: number | null;
};

/**
 * One Browser's tabs: the app's word, its tabs, groups and splits settled,
 * and what the page reads of them, worked out once as they change, so each
 * is the same object until then.
 */
export type SpaceTabs = {
  said: BrowserTabs;
  /**
   * The tabs the page shows: all but the hidden ones, which are the New Tab
   * page every Browser keeps (src/main/features/tabs/placeholder.rs) and a tab
   * closing for a pin that has gone. This says whether the space has tabs, as
   * `BrowserWindow::browser_with_tabs` does in the app, and `current` whether
   * the window shows one.
   */
  tabs: BrowserTab[];
  /** The same, by ID. */
  byId: Map<number, BrowserTab>;
  /** Those the sidebar's list shows: the tabs the app says are listed. */
  listed: BrowserTab[];
  /** The active tab, unless it is the hidden New Tab page. */
  current?: BrowserTab;
  /** The tab whose page has the whole window, if one has. */
  fullScreen?: BrowserTab;
  /** A tab in this space is signing in with Apple. */
  signingInWithApple: boolean;
  shape: BrowserShape;
};

/** The fields of a tab that say where it goes in the shape (`placesOf`). */
const PLACING = ["id", "role", "group", "split", "row", "width"] as const satisfies (keyof BrowserTab)[];

/** Whether both are the same tabs, each going where it did. */
const samePlaces = (a: BrowserTab[], b: BrowserTab[]) =>
  a.length === b.length && a.every((tab, at) => tab === b[at] || PLACING.every((field) => tab[field] === b[at][field]));

/**
 * Where a Browser's tabs go, of `tabs` and the `listed` ones among them: as
 * `kept` has it, if they go where they did, as they most often do while a load
 * tells of its progress many times a second.
 */
function placesOf(said: BrowserTabs, tabs: BrowserTab[], listed: BrowserTab[], kept: SpaceTabs | undefined) {
  if (kept && samePlaces(kept.said.tabs, said.tabs)) return { listed: kept.shape.listed, rows: kept.shape.rows };
  return {
    listed: settle(
      kept?.shape.listed,
      listed.map(({ id, group, split }) => ({ id, group, split }))
    ),
    rows: settleRows(kept?.shape.rows, rowsOf(tabs))
  };
}

/** A Browser's tabs, from the app's word, settled, its shape against `kept`'s. */
function spaceTabs(said: BrowserTabs, kept: SpaceTabs | undefined): SpaceTabs {
  const tabs = said.tabs.filter((tab) => tab.role !== "hidden");
  const listed = tabs.filter((tab) => tab.role === "listed");
  const current = tabs.find((tab) => tab.id === said.active);
  const fullScreen = said.tabs.find((tab) => tab.id === said.fullScreen);
  const shape: BrowserShape = {
    id: said.browser,
    space: said.space,
    ready: true,
    ...placesOf(said, tabs, listed, kept),
    groups: said.groups,
    splits: said.splits,
    links: said.links,
    peeks: said.peeks,
    active: current?.id ?? null,
    selected: said.peeks.find((peek) => peek.tab === current?.id)?.behind ?? current?.id ?? null,
    fullScreen: fullScreen?.id ?? null
  };
  return {
    said,
    tabs,
    byId: new Map(tabs.map((tab) => [tab.id, tab])),
    listed,
    current,
    fullScreen,
    signingInWithApple: said.tabs.some((tab) => tab.signingInWithApple),
    shape: kept && sameShape(kept.shape, shape) ? kept.shape : shape
  };
}

/** The split the tab is one side of, if it is in one; none for no tab. */
export const splitOf = (splits: readonly TabSplit[], tab: number | null) =>
  splits.find(({ first, second }) => first === tab || second === tab);

/** Each field the same object, or value. */
const sameShape = (a: BrowserShape, b: BrowserShape) =>
  (Object.keys(a) as (keyof BrowserShape)[]).every((key) => a[key] === b[key]);

/** `next`, or `kept` if it says the same. */
function settleLinks(kept: PinLink[], next: PinLink[]) {
  const sameLink = (a: PinLink, b: PinLink) =>
    a.pin === b.pin && sameItems(a.tabs, b.tabs) && sameItems(a.away, b.away);
  return kept.length === next.length && kept.every((link, index) => sameLink(link, next[index])) ? kept : next;
}

/** `next`, or `kept` if it says the same. */
function settlePeeks(kept: Peek[], next: Peek[]) {
  const samePeek = (a: Peek, b: Peek) => a.tab === b.tab && a.behind === b.behind && a.returned === b.returned;
  return kept.length === next.length && kept.every((peek, at) => samePeek(peek, next[at])) ? kept : next;
}

/** Whose tabs: a space's ID, or null for the window while it shows no space. */
export type Key = number | null;

/** A pin open in one of the window's Browsers, and the space whose Browser it is. */
export type SpaceLink = { space: Key; link: PinLink };

/** Each the same space and the same link. */
const sameSpaceLinks = (a: SpaceLink[], b: SpaceLink[]) =>
  a.length === b.length && a.every((each, at) => each.space === b[at].space && each.link === b[at].link);

/** Every open tab's ID across `spaces`, deduplicated and sorted ascending. */
function windowTabIds(spaces: Map<Key, SpaceTabs>): number[] {
  const ids = new Set<number>();
  for (const each of spaces.values()) {
    for (const tab of each.tabs) ids.add(tab.id);
  }
  return [...ids].sort((a, b) => a - b);
}

/**
 * What `of` reads of each of `spaces`, such as its splits, in one list: an
 * item the window's Browsers share, as they do a pin's tab and its peek,
 * once only, by `key`.
 */
function windowItems<T, K>(spaces: Map<Key, SpaceTabs>, of: (said: BrowserTabs) => T[], key: (item: T) => K): T[] {
  const seen = new Set<K>();
  const items: T[] = [];
  for (const each of spaces.values()) {
    for (const item of of(each.said)) {
      if (seen.has(key(item))) continue;
      seen.add(key(item));
      items.push(item);
    }
  }
  return items;
}

/**
 * Every Browser's tabs, by space. Each said again as it was is kept as the
 * object it was (utils/settle.ts), and each space's tabs are a new object
 * only when they change, so what reads one space is not drawn again for
 * another's.
 */
export class TabsStore {
  private spaces = new Map<Key, SpaceTabs>();
  // The pins open in every space's Browser, the same array while they are.
  private everyLink: SpaceLink[] = [];
  // Every open tab's ID across the window's Browsers, sorted by ID so moving
  // a tab never moves its <wren-view>.
  private everyTabId: number[] = [];
  // Every split across the window's Browsers, so a hidden split keeps its halves.
  private everySplit: TabSplit[] = [];
  // Every peek across the window's Browsers, so a hidden peek keeps its card.
  private everyPeek: Peek[] = [];
  // The space the window's tabs are under; undefined until any are said so.
  private front: Key | undefined = undefined;
  private listeners = new Set<() => void>();
  // What reads one tab, by its ID, which is the same in every space.
  private tabListeners = new Map<number, Set<() => void>>();
  // What draws a tab selected, by the tab's ID.
  private selectionListeners = new Map<number, Set<() => void>>();
  // What draws the peek in front of a tab, if there is one: every row of the list.
  private peekListeners = new Set<() => void>();
  // No tab is drawn selected: the omnibox for a new tab is open.
  private noneSelected = false;
  /** What is marked in the sidebar. Nothing is once the window shows another space. */
  readonly marks = new Marks();

  /** The tabs of `space`, or undefined while there are none said: its Browser hasn't been heard of, or is on the way. */
  get = (space: Key) => this.spaces.get(space);

  /**
   * The pins open in each of the window's Browsers, with their spaces. A
   * window has one tab for each favourite, which every space draws open
   * (features/sidebar/items.ts). The same array until one changes.
   */
  links = () => this.everyLink;

  /** Every open tab's ID across the window's Browsers, sorted ascending; the same array until a tab opens or closes. */
  tabIds = () => this.everyTabId;

  /** Every split across the window's Browsers; the same array until one changes. */
  splits = () => this.everySplit;

  /** Every peek across the window's Browsers; the same array until one changes. */
  peeks = () => this.everyPeek;

  /** macOS presents the sheet over the whole window, whichever tab asked for it. */
  signingInWithApple = () => {
    for (const space of this.spaces.values()) if (space.signingInWithApple) return true;
    return false;
  };

  /** Tab `id`, in whichever of the window's Browsers it is; undefined once it is in none. */
  tab = (id: number) => {
    for (const space of this.spaces.values()) {
      const tab = space.byId.get(id);
      if (tab) return tab;
    }
    return undefined;
  };

  /** The window's tabs; undefined until the app has said them. */
  window = () => (this.front === undefined ? undefined : this.spaces.get(this.front));

  /** Hears every change to any space's tabs. */
  subscribe = (listener: () => void) => {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  };

  /** Hears the changes to tab `id`, in any space: its fields, or its coming or going. */
  subscribeTab = (id: number, listener: () => void) => {
    let listeners = this.tabListeners.get(id);
    if (!listeners) this.tabListeners.set(id, (listeners = new Set()));
    listeners.add(listener);
    return () => {
      listeners.delete(listener);
      if (!listeners.size) this.tabListeners.delete(id);
    };
  };

  /** Hears as the peeks of any space change, or the window shows another space's. */
  subscribePeeks = (listener: () => void) => {
    this.peekListeners.add(listener);
    return () => void this.peekListeners.delete(listener);
  };

  /**
   * The tab a space's sidebar draws selected, of the space's tabs as `get`
   * or `window` gives them: its active tab, or the tab behind it while that
   * is a peek (`BrowserShape.selected`), or none while none is drawn
   * selected (`setNoneSelected`).
   */
  selected = (tabs: SpaceTabs | undefined) => (this.noneSelected ? null : (tabs?.shape.selected ?? null));

  /** Hears as any of the tabs `ids` becomes the one drawn selected, or stops being it. */
  subscribeSelected = (ids: readonly number[], listener: () => void) => {
    for (const id of ids) {
      let listeners = this.selectionListeners.get(id);
      if (!listeners) this.selectionListeners.set(id, (listeners = new Set()));
      listeners.add(listener);
    }
    return () => {
      for (const id of ids) {
        const listeners = this.selectionListeners.get(id);
        listeners?.delete(listener);
        if (listeners && !listeners.size) this.selectionListeners.delete(id);
      }
    };
  };

  /** While `none`, no space draws a tab selected: the omnibox for a new tab is open, and its row is the selected one. */
  setNoneSelected(none: boolean) {
    if (none === this.noneSelected) return;
    this.noneSelected = none;
    for (const { shape } of this.spaces.values()) this.tellSelection(shape.selected);
  }

  private tellSelection(...ids: (number | null)[]) {
    for (const id of ids) if (id !== null) this.selectionListeners.get(id)?.forEach((listener) => listener());
  }

  private tellPeeks() {
    for (const listener of this.peekListeners) listener();
  }

  /** Follows the app's word on the tabs; returns what stops it. */
  follow() {
    if (!hasApp) return () => {};
    // The app's messages and its answer come in the order it sent them, so
    // the answer is newer than every message heard before it, and the app
    // sends what changed after it against the tabs it answered with.
    let live = true;
    const stops = [
      tabs.onList((said) => this.take([said])),
      tabs.onChanged((changed) => this.change(changed)),
      tabs.onActive((changed) => this.activate(changed))
    ];
    tabs.list().then((every) => live && this.take(every), logFailure);
    return () => {
      live = false;
      stops.forEach((stop) => stop());
    };
  }

  /** Applies whole tab lists from the app (initial load or structure/order changes). */
  take(every: BrowserTabs[]) {
    for (const said of every) {
      updateReceived();
      const kept = this.spaces.get(said.space)?.said;
      const switches = said.front && this.front !== said.space;
      if (switches) {
        this.front = said.space;
        this.marks.clear();
      }
      this.update(said.space, {
        ...said,
        tabs: settle(kept?.tabs, said.tabs),
        groups: settle(kept?.groups, said.groups),
        splits: settle(kept?.splits, said.splits),
        links: settleLinks(kept?.links ?? [], said.links),
        peeks: settlePeeks(kept?.peeks ?? [], said.peeks)
      });
      // A space heard of for the first time has told of its own.
      if (switches && kept) this.tellPeeks();
    }
  }

  // A tab's change, or the active tab's, is for the tabs the page was last
  // sent whole. The page ignores one for a space it has none of, or for a
  // tab it doesn't have: that happens only for a change the page hears
  // before the whole list it doesn't have yet, which says it too.
  /** Applies incremental field changes for tabs already known in `space`. */
  change({ space, tabs: changed, links }: TabsChanged) {
    const kept = this.spaces.get(space)?.said;
    if (!kept) return;
    const said = { ...kept, tabs: settleSome(kept.tabs, changed), links: settleLinks(kept.links, links) };
    // It says nothing new, as of a tab whose load has got no further.
    if (said.tabs === kept.tabs && said.links === kept.links) return;
    updateReceived();
    this.update(space, said);
  }

  /** Applies an active-tab change for `space` without changing list order. */
  activate({ space, active }: ActiveChanged) {
    const kept = this.spaces.get(space)?.said;
    if (!kept) return;
    updateReceived();
    this.update(space, { ...kept, active });
  }

  // Keeps a space's tabs as said, telling what reads each tab that changed,
  // then everything that reads any.
  private update(space: Key, said: BrowserTabs) {
    const kept = this.spaces.get(space);
    const next = spaceTabs(said, kept);
    this.spaces.set(space, next);
    if (said.links !== kept?.said.links) {
      const links = [...this.spaces].flatMap(([space, tabs]) => tabs.said.links.map((link) => ({ space, link })));
      if (!sameSpaceLinks(this.everyLink, links)) this.everyLink = links;
    }
    const changed = [...next.byId].flatMap(([id, tab]) => (kept?.byId.get(id) === tab ? [] : [id]));
    const gone = [...(kept?.byId.keys() ?? [])].filter((id) => !next.byId.has(id));
    // What the window keeps across its spaces is gone through again only as a
    // tab, a split or a peek comes or goes. A tab can come with a field the
    // list only draws, as the placeholder becomes a tab like any other once it
    // leaves the New Tab page.
    const comes = changed.some((id) => !kept?.byId.has(id));
    const { splits, peeks } = said;
    if (comes || gone.length || splits !== kept?.said.splits || peeks !== kept.said.peeks) this.updateWindowItems();
    for (const id of [...changed, ...gone]) this.tabListeners.get(id)?.forEach((listener) => listener());
    const was = kept?.shape.selected ?? null;
    if (was !== next.shape.selected) this.tellSelection(was, next.shape.selected);
    if (peeks !== kept?.said.peeks) this.tellPeeks();
    for (const listener of this.listeners) listener();
  }

  // What the window keeps of its tabs, splits and peeks across its spaces.
  private updateWindowItems() {
    const ids = windowTabIds(this.spaces);
    if (!sameItems(this.everyTabId, ids)) this.everyTabId = ids;
    const splits = windowItems(
      this.spaces,
      (said) => said.splits,
      (split) => split.id
    );
    if (!sameItems(this.everySplit, splits)) this.everySplit = splits;
    const peeks = windowItems(
      this.spaces,
      (said) => said.peeks,
      (peek) => peek.tab
    );
    if (!sameItems(this.everyPeek, peeks)) this.everyPeek = peeks;
  }
}
