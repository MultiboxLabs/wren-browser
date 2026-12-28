import { afterAll, beforeAll, beforeEach, describe, expect, test } from "bun:test";
import { holdForDrag } from "@/utils/drag-hold";
import { type Carried, carry, draggedIn, dragProfile, droppedItems, writeDrag } from "./drag-data";

const HOME = dragProfile("Default", false);
const WORK = dragProfile("Profile 1", false);
const HOME_PRIVATE = dragProfile("Default", true);

const element = {} as HTMLElement;
const tab: Carried = {
  items: [{ tab: 7 }],
  kind: "tab",
  type: "normal",
  tokens: ["token"],
  key: "tab:7",
  keys: ["tab:7"],
  space: 1,
  grab: 0,
  element,
  holdout: false,
  face: null
};
const pin: Carried = { ...tab, items: [{ pin: 3 }], type: "pinned", tokens: [], key: "pin:3", keys: ["pin:3"] };

/** A drag's data, which says nothing but its types until it is dropped. */
function dataOf(given: Record<string, string> = {}) {
  const data = new Map(Object.entries(given));
  return {
    get types() {
      return [...data.keys()];
    },
    // Chromium gives its types in lower case.
    setData: (type: string, value: string) => void data.set(type.toLowerCase(), value),
    getData: (type: string) => data.get(type) ?? ""
  } as unknown as DataTransfer;
}

function dragOf(mine: Carried, profile: string | null) {
  const data = dataOf();
  writeDrag(data, mine, profile);
  return data;
}

describe("a drag from another window", () => {
  test("may bring a tab of the list of its own profile, or of another that is kept", () => {
    expect(draggedIn(dragOf(tab, HOME), HOME)).toEqual({ kind: "tab", type: "normal", mine: null });
    expect(draggedIn(dragOf(tab, WORK), HOME)).toEqual({ kind: "tab", type: "normal", mine: null });
  });

  test("crosses to and from an off-the-record side only within that side", () => {
    expect(draggedIn(dragOf(tab, HOME_PRIVATE), HOME)).toBeNull();
    expect(draggedIn(dragOf(tab, HOME), HOME_PRIVATE)).toBeNull();
    expect(draggedIn(dragOf(tab, HOME_PRIVATE), HOME_PRIVATE)).not.toBeNull();
  });

  test("brings no pin, nothing to a space being made, and nothing of no profile", () => {
    expect(draggedIn(dragOf(pin, HOME), HOME)).toBeNull();
    expect(draggedIn(dragOf(tab, HOME), null)).toBeNull();
    expect(draggedIn(dragOf(tab, null), HOME)).toBeNull();
  });

  test("moves what its tokens name, and nothing for data that names none", () => {
    const data = dragOf(tab, HOME);
    expect(droppedItems(data, { kind: "tab", type: "normal", mine: null })).toEqual([{ carried: "token" }]);
    for (const said of ["", "not JSON", "{}", '{"tokens":"token"}']) {
      const forged = dataOf({ "application/x-wren-item": said });
      expect(droppedItems(forged, { kind: "tab", type: "normal", mine: null })).toEqual([]);
    }
    const mixed = dataOf({ "application/x-wren-item": '{"tokens":["token",7]}' });
    expect(droppedItems(mixed, { kind: "tab", type: "normal", mine: null })).toEqual([{ carried: "token" }]);
  });
});

test("a link or a file is an address, and other data is nothing the sidebar takes", () => {
  expect(draggedIn(dataOf({ "text/uri-list": "https://a.test/" }), HOME)).toEqual({
    kind: "address",
    type: null,
    mine: null
  });
  expect(draggedIn(dataOf({ "text/plain": "words" }), HOME)).toBeNull();
});

describe("this page's own drag", () => {
  const real = { window: globalThis.window, document: globalThis.document };
  beforeAll(() => {
    globalThis.window = new EventTarget() as unknown as Window & typeof globalThis;
    globalThis.document = { documentElement: { dataset: {} } } as unknown as Document;
  });
  afterAll(() => {
    Object.assign(globalThis, real);
  });
  beforeEach(() => window.dispatchEvent(new Event("dragend")));

  test("is known until it ends, a pin's too, and moves the items it picked up", () => {
    holdForDrag();
    carry(pin);
    const data = dragOf(pin, null);
    const dragged = draggedIn(data, HOME);
    expect(dragged).toEqual({ kind: "tab", type: "pinned", mine: pin });
    expect(droppedItems(data, dragged!)).toEqual([{ pin: 3 }]);
    window.dispatchEvent(new Event("dragend"));
    expect(draggedIn(data, HOME)).toBeNull();
  });

  test("is not one of another window's that says something else", () => {
    holdForDrag();
    carry(pin);
    expect(draggedIn(dragOf(tab, HOME), HOME)).toEqual({ kind: "tab", type: "normal", mine: null });
  });
});
