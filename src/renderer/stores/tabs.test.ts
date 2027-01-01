import { describe, expect, test } from "bun:test";
import type { BrowserTab, BrowserTabs, Peek, PinLink, TabGroup, TabSplit } from "@/ipc";
import { Marks } from "./marks";
import { splitOf, TabsStore } from "./tabs";

function makeTab(id: number, overrides: Partial<BrowserTab> = {}): BrowserTab {
  return {
    id,
    title: `Tab ${id}`,
    url: `https://example.com/${id}`,
    favicon: null,
    loading: false,
    progress: 0,
    canGoBack: false,
    canGoForward: false,
    crashed: false,
    discarded: false,
    signingInWithApple: false,
    capturingScreen: false,
    beingCaptured: false,
    camera: false,
    microphone: false,
    audible: false,
    muted: false,
    group: null,
    split: null,
    row: `row-${id}`,
    width: null,
    role: "listed",
    carry: null,
    ...overrides
  };
}

function makeBrowserTabs(overrides: Partial<BrowserTabs> = {}): BrowserTabs {
  return {
    browser: 1,
    space: 10,
    front: true,
    tabs: [],
    active: null,
    fullScreen: null,
    groups: [],
    splits: [],
    links: [],
    peeks: [],
    ...overrides
  };
}

describe("TabsStore", () => {
  test("finds a tab in whichever space it is, until it closes", () => {
    const store = new TabsStore();
    store.take([
      makeBrowserTabs({ tabs: [makeTab(1)] }),
      makeBrowserTabs({ browser: 2, space: 20, front: false, tabs: [makeTab(2)] })
    ]);
    expect(store.tab(2)?.title).toBe("Tab 2");
    store.take([makeBrowserTabs({ browser: 2, space: 20, front: false })]);
    expect(store.tab(2)).toBeUndefined();
    expect(store.tab(1)?.id).toBe(1);
  });

  test("initial take populates space, front window, role filters, active, and fullScreen", () => {
    const store = new TabsStore();
    expect(store.window()).toBeUndefined();
    expect(store.get(10)).toBeUndefined();

    const hidden = makeTab(1, { role: "hidden", url: "chrome://newtab/" });
    const listed1 = makeTab(2, { role: "listed", group: "g1" });
    const pinTab = makeTab(3, { role: "pin" });
    const peekTab = makeTab(4, { role: "peek" });
    const groups: TabGroup[] = [{ id: "g1", title: "Work", color: "blue", collapsed: false, carry: null }];
    const links: PinLink[] = [{ pin: 100, tabs: [3], away: [false] }];
    const peeks: Peek[] = [{ tab: 4, behind: 3, from: [20, 40], returned: false }];

    store.take([
      makeBrowserTabs({
        browser: 7,
        space: 10,
        front: true,
        tabs: [hidden, listed1, pinTab, peekTab],
        active: 2,
        fullScreen: 2,
        groups,
        links,
        peeks
      })
    ]);

    const space = store.get(10);
    expect(space).toBeDefined();
    expect(store.window()).toBe(space);
    expect(space!.tabs.map((t) => t.id)).toEqual([2, 3, 4]);
    expect(space!.listed.map((t) => t.id)).toEqual([2]);
    expect(space!.byId.has(1)).toBe(false);
    expect(space!.byId.get(3)).toEqual(pinTab);
    expect(space!.current?.id).toBe(2);
    expect(space!.fullScreen?.id).toBe(2);
    expect(space!.shape).toEqual({
      id: 7,
      space: 10,
      ready: true,
      listed: [{ id: 2, group: "g1", split: null }],
      rows: [
        { id: "row-2", tabs: [2], widths: [null] },
        { id: "row-3", tabs: [3], widths: [null] }
      ],
      groups,
      splits: [],
      links,
      peeks,
      active: 2,
      selected: 2,
      fullScreen: 2
    });
  });

  test("signing in with Apple follows the requesting tab even when another tab becomes active", () => {
    const store = new TabsStore();
    store.take([makeBrowserTabs({ tabs: [makeTab(1), makeTab(2)], active: 1 })]);
    expect(store.signingInWithApple()).toBe(false);
    const shape = store.window()!.shape;
    store.change({ space: 10, tabs: [makeTab(1, { signingInWithApple: true })], links: [] });
    expect(store.signingInWithApple()).toBe(true);
    expect(store.window()!.shape).toBe(shape);
    store.activate({ space: 10, active: 2 });
    expect(store.signingInWithApple()).toBe(true);
    store.change({ space: 10, tabs: [makeTab(1)], links: [] });
    expect(store.signingInWithApple()).toBe(false);
  });

  test("the window keeps the aurora until the last request across its spaces ends or its tab closes", () => {
    const store = new TabsStore();
    store.take([
      makeBrowserTabs({ space: 10, tabs: [makeTab(1, { signingInWithApple: true })], active: 1 }),
      makeBrowserTabs({ space: 11, front: false, tabs: [makeTab(2, { signingInWithApple: true })], active: 2 })
    ]);
    expect(store.signingInWithApple()).toBe(true);
    store.change({ space: 10, tabs: [makeTab(1)], links: [] });
    expect(store.signingInWithApple()).toBe(true);
    store.take([makeBrowserTabs({ space: 11, front: false, tabs: [] })]);
    expect(store.signingInWithApple()).toBe(false);
  });

  test("hidden active tab yields null current, active, and selected", () => {
    const store = new TabsStore();
    store.take([
      makeBrowserTabs({
        space: 10,
        tabs: [makeTab(1, { role: "hidden" })],
        active: 1
      })
    ]);

    const space = store.get(10)!;
    expect(space.tabs).toEqual([]);
    expect(space.current).toBeUndefined();
    expect(space.shape.active).toBeNull();
    expect(space.shape.selected).toBeNull();
  });

  test("peek active tab selects the tab behind it in shape.selected and store.selected", () => {
    const store = new TabsStore();
    store.take([
      makeBrowserTabs({
        space: 10,
        tabs: [makeTab(10, { role: "pin" }), makeTab(11, { role: "peek" })],
        peeks: [{ tab: 11, behind: 10, from: null, returned: false }],
        active: 11
      })
    ]);

    const space = store.get(10)!;
    expect(space.shape.active).toBe(11);
    expect(space.shape.selected).toBe(10);
    expect(store.selected(space)).toBe(10);
  });

  test("setNoneSelected suppresses selection and notifies only selected tab listeners", () => {
    const store = new TabsStore();
    store.take([
      makeBrowserTabs({ space: 1, front: true, tabs: [makeTab(1), makeTab(2)], active: 1 }),
      makeBrowserTabs({ space: 2, front: false, tabs: [makeTab(3)], active: 3 })
    ]);

    let tab1Sel = 0;
    let tab2Sel = 0;
    let tab3Sel = 0;
    store.subscribeSelected([1], () => tab1Sel++);
    store.subscribeSelected([2], () => tab2Sel++);
    store.subscribeSelected([3], () => tab3Sel++);

    store.setNoneSelected(true);
    expect(store.selected(store.get(1))).toBeNull();
    expect(store.selected(store.get(2))).toBeNull();
    expect(tab1Sel).toBe(1);
    expect(tab2Sel).toBe(0);
    expect(tab3Sel).toBe(1);

    // Repeating same value is a no-op.
    store.setNoneSelected(true);
    expect(tab1Sel).toBe(1);
    expect(tab3Sel).toBe(1);

    store.setNoneSelected(false);
    expect(store.selected(store.get(1))).toBe(1);
    expect(tab1Sel).toBe(2);
    expect(tab2Sel).toBe(0);
    expect(tab3Sel).toBe(2);
  });

  test("incremental change preserves shape identity and notifies only changed tab subscribers", () => {
    const store = new TabsStore();
    store.take([
      makeBrowserTabs({
        space: 10,
        tabs: [makeTab(1, { title: "One" }), makeTab(2, { title: "Two" })],
        active: 1
      })
    ]);

    const shapeBefore = store.get(10)!.shape;
    const tab2Before = store.get(10)!.byId.get(2);
    const idsBefore = store.tabIds();

    let tab1Calls = 0;
    let tab2Calls = 0;
    let anyCalls = 0;
    const stop1 = store.subscribeTab(1, () => tab1Calls++);
    const stop2 = store.subscribeTab(2, () => tab2Calls++);
    const stopAny = store.subscribe(() => anyCalls++);

    store.change({
      space: 10,
      tabs: [makeTab(1, { title: "One Updated", loading: true, progress: 50 })],
      links: []
    });

    expect(tab1Calls).toBe(1);
    expect(tab2Calls).toBe(0);
    expect(anyCalls).toBe(1);
    expect(store.get(10)!.shape).toBe(shapeBefore);
    expect(store.get(10)!.byId.get(2)).toBe(tab2Before);
    expect(store.get(10)!.byId.get(1)!.title).toBe("One Updated");
    expect(store.tabIds()).toBe(idsBefore);

    // Unsubscribing stops notifications.
    stop1();
    stop2();
    stopAny();
    store.change({ space: 10, tabs: [makeTab(1, { title: "Again" })], links: [] });
    expect(tab1Calls).toBe(1);
    expect(anyCalls).toBe(1);
  });

  test("incremental change ignores unknown spaces and detects role transitions", () => {
    const store = new TabsStore();
    // Unknown space is ignored safely.
    store.change({ space: 999, tabs: [makeTab(1)], links: [] });
    expect(store.get(999)).toBeUndefined();

    // Hidden placeholder transitioning to listed updates tabIds and shape.listed.
    store.take([
      makeBrowserTabs({
        space: 10,
        tabs: [makeTab(1, { role: "hidden" })],
        active: 1
      })
    ]);
    expect(store.tabIds()).toEqual([]);
    expect(store.get(10)!.shape.listed).toEqual([]);

    store.change({
      space: 10,
      tabs: [makeTab(1, { role: "listed", url: "https://wrenbrowser.com" })],
      links: []
    });
    expect(store.tabIds()).toEqual([1]);
    expect(store.get(10)!.shape.listed).toEqual([{ id: 1, group: null, split: null }]);
    expect(store.get(10)!.shape.active).toBe(1);
  });

  test("activate updates active and notifies only previous and next selected tabs", () => {
    const store = new TabsStore();
    store.take([
      makeBrowserTabs({
        space: 10,
        tabs: [makeTab(1), makeTab(2), makeTab(3)],
        active: 1
      })
    ]);

    let sel1 = 0;
    let sel2 = 0;
    let sel3 = 0;
    let tab1 = 0;
    store.subscribeSelected([1], () => sel1++);
    store.subscribeSelected([2], () => sel2++);
    store.subscribeSelected([3], () => sel3++);
    store.subscribeTab(1, () => tab1++);

    store.activate({ space: 10, active: 2 });
    expect(store.get(10)!.shape.active).toBe(2);
    expect(store.get(10)!.shape.selected).toBe(2);
    expect(sel1).toBe(1);
    expect(sel2).toBe(1);
    expect(sel3).toBe(0);
    // Individual tab content did not change.
    expect(tab1).toBe(0);

    // Unknown space is ignored.
    store.activate({ space: 404, active: 3 });
    expect(sel3).toBe(0);
  });

  test("switching front space clears Marks, while updating the same front space keeps them", () => {
    const store = new TabsStore();
    store.take([makeBrowserTabs({ space: 1, front: true, tabs: [makeTab(1)] })]);
    store.marks.set(["tab:1"]);
    expect(store.marks.has("tab:1")).toBe(true);

    // Same front space: marks stay.
    store.take([makeBrowserTabs({ space: 1, front: true, tabs: [makeTab(1), makeTab(2)] })]);
    expect(store.marks.has("tab:1")).toBe(true);

    // Background space update: marks stay, front unchanged.
    store.take([makeBrowserTabs({ space: 2, front: false, tabs: [makeTab(3)] })]);
    expect(store.window()!.shape.space).toBe(1);
    expect(store.marks.has("tab:1")).toBe(true);

    // Switching front to space 2 clears marks.
    store.take([makeBrowserTabs({ space: 2, front: true, tabs: [makeTab(3)] })]);
    expect(store.window()!.shape.space).toBe(2);
    expect(store.marks.any).toBe(false);
  });

  test("aggregates sorted tabIds, links, splits, and peeks across spaces with reference stability", () => {
    const store = new TabsStore();
    const sharedSplit: TabSplit = { id: "s1", first: 20, second: 10, ratio: 0.5, stacked: false };
    const sharedPeek: Peek = { tab: 30, behind: 10, from: null, returned: false };
    const link1: PinLink = { pin: 1, tabs: [10], away: [false] };
    const link2: PinLink = { pin: 2, tabs: [5], away: [true] };

    store.take([
      makeBrowserTabs({
        space: 1,
        front: true,
        tabs: [makeTab(20), makeTab(10), makeTab(30, { role: "peek" })],
        splits: [sharedSplit],
        peeks: [sharedPeek],
        links: [link1]
      }),
      makeBrowserTabs({
        space: 2,
        front: false,
        tabs: [makeTab(5), makeTab(10)],
        splits: [{ ...sharedSplit }],
        peeks: [{ ...sharedPeek }],
        links: [link2]
      })
    ]);

    expect(store.tabIds()).toEqual([5, 10, 20, 30]);
    expect(store.splits()).toHaveLength(1);
    expect(store.peeks()).toHaveLength(1);
    expect(store.links()).toEqual([
      { space: 1, link: link1 },
      { space: 2, link: link2 }
    ]);

    const idsBefore = store.tabIds();
    const splitsBefore = store.splits();
    const peeksBefore = store.peeks();
    const linksBefore = store.links();

    // Repeating identical snapshot keeps array references identical.
    store.take([
      makeBrowserTabs({
        space: 1,
        front: true,
        tabs: [makeTab(20), makeTab(10), makeTab(30, { role: "peek" })],
        splits: [{ ...sharedSplit }],
        peeks: [{ ...sharedPeek }],
        links: [{ pin: 1, tabs: [10], away: [false] }]
      })
    ]);

    expect(store.tabIds()).toBe(idsBefore);
    expect(store.splits()).toBe(splitsBefore);
    expect(store.peeks()).toBe(peeksBefore);
    expect(store.links()).toBe(linksBefore);
  });

  test("subscribeTab notifies when a tab disappears from a space", () => {
    const store = new TabsStore();
    store.take([makeBrowserTabs({ space: 1, tabs: [makeTab(1), makeTab(2)] })]);

    let tab2Calls = 0;
    store.subscribeTab(2, () => tab2Calls++);

    store.take([makeBrowserTabs({ space: 1, tabs: [makeTab(1)] })]);
    expect(tab2Calls).toBe(1);
    expect(store.get(1)!.byId.has(2)).toBe(false);
  });
});

describe("Marks", () => {
  test("set, toggle, keep, and clear notify only affected IDs", () => {
    const marks = new Marks();
    let a = 0;
    let b = 0;
    let c = 0;
    const stopA = marks.subscribe(["tab:1"], () => a++);
    marks.subscribe(["tab:2"], () => b++);
    marks.subscribe(["tab:3"], () => c++);

    expect(marks.any).toBe(false);

    marks.set(["tab:1", "tab:2"]);
    expect(marks.any).toBe(true);
    expect(marks.has("tab:1")).toBe(true);
    expect(marks.has("tab:2")).toBe(true);
    expect([a, b, c]).toEqual([1, 1, 0]);

    // Setting the same set notifies nobody.
    marks.set(["tab:1", "tab:2"]);
    expect([a, b, c]).toEqual([1, 1, 0]);

    // Toggling a partially marked split marks all its IDs; toggling again unmarks them.
    marks.toggle(["tab:2", "tab:3"]);
    expect(marks.has("tab:2")).toBe(true);
    expect(marks.has("tab:3")).toBe(true);
    expect([a, b, c]).toEqual([1, 1, 1]);

    marks.toggle(["tab:2", "tab:3"]);
    expect(marks.has("tab:2")).toBe(false);
    expect(marks.has("tab:3")).toBe(false);
    expect(marks.has("tab:1")).toBe(true);
    expect([a, b, c]).toEqual([1, 2, 2]);

    // keep drops gone IDs and is a no-op if all marked remain.
    marks.keep(new Set(["tab:1", "tab:99"]));
    expect([a, b, c]).toEqual([1, 2, 2]);
    marks.keep(new Set(["tab:99"]));
    expect(marks.any).toBe(false);
    expect([a, b, c]).toEqual([2, 2, 2]);

    // clear when already empty is a no-op.
    marks.clear();
    expect([a, b, c]).toEqual([2, 2, 2]);

    stopA();
    marks.set(["tab:1"]);
    expect(a).toBe(2);
    marks.clear();
    expect(marks.any).toBe(false);
  });
});

describe("what a tab's change tells", () => {
  const started = () => {
    const store = new TabsStore();
    store.take([makeBrowserTabs({ tabs: [makeTab(1), makeTab(2)], active: 1 })]);
    return store;
  };

  test("a change that says nothing new tells no one", () => {
    const store = started();
    const before = store.window();
    let told = 0;
    store.subscribe(() => told++);
    store.change({ space: 10, tabs: [makeTab(1)], links: [] });
    expect(told).toBe(0);
    expect(store.window()).toBe(before);
  });

  test("a title leaves the shape as it was, and a new width or row changes it", () => {
    const store = started();
    const { shape } = store.window()!;
    store.change({ space: 10, tabs: [makeTab(2, { title: "New" })], links: [] });
    expect(store.window()!.shape).toBe(shape);
    expect(store.window()!.listed[1].title).toBe("New");
    expect(store.tab(2)?.title).toBe("New");

    store.change({ space: 10, tabs: [makeTab(2, { title: "New", width: 0.5 })], links: [] });
    expect(store.window()!.shape.rows[1].widths).toEqual([0.5]);
    store.change({ space: 10, tabs: [makeTab(2, { title: "New", row: "row-1" })], links: [] });
    expect(store.window()!.shape.rows).toEqual([{ id: "row-1", tabs: [1, 2], widths: [null, null] }]);
  });

  test("peeks are told of as one comes or goes, or another space's show, and not as a title changes", () => {
    const store = started();
    let told = 0;
    store.subscribePeeks(() => told++);
    store.change({ space: 10, tabs: [makeTab(2, { title: "New" })], links: [] });
    expect(told).toBe(0);

    const peeks: Peek[] = [{ tab: 3, behind: 1, from: null, returned: false }];
    store.take([makeBrowserTabs({ tabs: [makeTab(1), makeTab(2), makeTab(3, { role: "peek" })], active: 3, peeks })]);
    expect(told).toBe(1);
    store.take([makeBrowserTabs({ browser: 2, space: 20 })]);
    expect(told).toBe(2);
  });

  test("a peek that returns to where it left from is told of, which makes it take its place", () => {
    const store = started();
    const tabs = [makeTab(1), makeTab(2), makeTab(3, { role: "peek" })];
    const peek: Peek = { tab: 3, behind: 1, from: null, returned: false };
    store.take([makeBrowserTabs({ tabs, active: 3, peeks: [peek] })]);
    store.take([makeBrowserTabs({ tabs, active: 3, peeks: [{ ...peek, returned: true }] })]);
    expect(store.window()!.shape.peeks[0].returned).toBe(true);
  });
});

describe("splitOf", () => {
  test("finds the split a tab is either side of", () => {
    const split: TabSplit = { id: "a", first: 1, second: 2, ratio: 0.5, stacked: false };
    expect(splitOf([split], 1)).toBe(split);
    expect(splitOf([split], 2)).toBe(split);
    expect(splitOf([split], 3)).toBeUndefined();
    expect(splitOf([split], null)).toBeUndefined();
  });
});
