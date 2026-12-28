import { describe, expect, test } from "bun:test";
import { PEEK_FRAME } from "@/features/peek/places";
import type { TabSplit } from "@/ipc";
import type { Arranged, Placement } from "./placement";
import { WHOLE } from "./placement";
import { type SlotContext, slotOf } from "./slots";
import { HALVES, splitPlaces } from "./split";

const split: TabSplit = { id: "s", first: 1, second: 2, ratio: 0.5, stacked: false };
const halves = new Map(splitPlaces(split, split.ratio));

const context = (more: Partial<SlotContext> = {}): SlotContext => ({
  active: 3,
  laidOut: more.active ?? 3,
  peekTabs: new Set(),
  peekBehind: new Map(),
  splitPlaces: halves,
  arranged: null,
  preview: null,
  fullScreen: false,
  bare: false,
  margins: true,
  besidePanel: false,
  underButtons: false,
  barAtop: false,
  ...more
});
const shown = (given: SlotContext, ids = [1, 2, 3, 4]) => ids.filter((id) => slotOf(id, given).visible);

describe("which tabs show", () => {
  test("the active one alone, with all of the room", () => {
    expect(shown(context())).toEqual([3]);
    expect(slotOf(3, context())).toMatchObject({ place: WHOLE, surface: "card", inFront: false, arranged: false });
    expect(shown(context({ active: null, laidOut: null }))).toEqual([]);
  });

  test("both of its split's, and a hidden split's keep their halves, the objects they were given", () => {
    expect(shown(context({ active: 1, split }))).toEqual([1, 2]);
    expect(slotOf(2, context()).visible).toBe(false);
    expect(slotOf(2, context()).place).toBe(halves.get(2)!);
  });

  test("a peek, and what it is in front of", () => {
    const peeking = context({
      active: 4,
      laidOut: 1,
      split,
      peek: 4,
      peekTabs: new Set([4]),
      peekBehind: new Map([
        [1, 4],
        [2, 4]
      ])
    });
    expect(shown(peeking)).toEqual([1, 2, 4]);
    expect(slotOf(4, peeking)).toMatchObject({ inFront: true, place: { style: PEEK_FRAME }, behindPeek: undefined });
    expect([1, 2, 3].map((id) => slotOf(id, peeking).behindPeek)).toEqual([4, 4, undefined]);
    // Its card stands clear of the window's buttons.
    expect(slotOf(4, { ...peeking, underButtons: true }).underButtons).toBe(false);
    expect(slotOf(1, { ...peeking, underButtons: true }).underButtons).toBe(true);
  });

  test("the one in full screen alone, with the window to itself, a peek's too", () => {
    const full = context({ active: 4, fullScreen: true, peekTabs: new Set([4]), peekBehind: new Map([[1, 4]]) });
    expect(shown(full)).toEqual([4]);
    expect(slotOf(4, full)).toMatchObject({ place: WHOLE, surface: "fullScreen", bar: false, join: undefined });
    // A hidden tab keeps what it had.
    expect(slotOf(1, full)).toMatchObject({ visible: false, surface: "card", behindPeek: 4 });
  });
});

describe("a layout that arranges the pages itself", () => {
  const columns = new Map<number, Placement>([1, 2, 3].map((id) => [id, { style: { left: id }, beside: true }]));
  const arranged = { shows: true, places: columns, drawn: new Set([1, 2]), ahead: new Set([2]) } as unknown as Arranged;

  test("says which show, and where", () => {
    const given = context({ active: 1, arranged });
    expect(shown(given)).toEqual([1, 2]);
    expect(slotOf(1, given)).toMatchObject({ arranged: true, ahead: false });
    expect(slotOf(1, given).place).toBe(columns.get(1)!);
    expect(slotOf(2, given).ahead).toBe(true);
    expect(slotOf(4, given)).toMatchObject({ arranged: false, place: WHOLE });
  });

  test("has every page it draws behind a peek", () => {
    const given = context({
      active: 4,
      laidOut: 1,
      peek: 4,
      peekTabs: new Set([4]),
      peekBehind: new Map([[1, 4]]),
      arranged
    });
    expect([1, 2, 3].map((id) => slotOf(id, given).behindPeek)).toEqual([4, 4, undefined]);
  });

  test("gives way to a page in full screen, and shows nothing while it has no tab to", () => {
    expect(shown(context({ active: 2, fullScreen: true, arranged }))).toEqual([2]);
    expect(shown(context({ active: 3, arranged: { ...arranged, shows: false } }))).toEqual([3]);
  });
});

describe("how a slot looks", () => {
  test("it makes room for a tab dragged to its edge, unless it has a place of its own", () => {
    const dragged = context({ preview: { tab: 3, side: "left" } });
    expect(slotOf(3, dragged)).toMatchObject({ half: "right", place: HALVES.right });
    expect(slotOf(1, context({ active: 1, split, preview: { tab: 1, side: "left" } })).half).toBeUndefined();
  });

  test("its corners are square where it meets another card, without margins alone, while it shows", () => {
    const flush = context({ margins: false, besidePanel: true });
    expect(slotOf(3, flush).join).toBe("right");
    expect(slotOf(3, { ...flush, margins: true }).join).toBeUndefined();
    expect(slotOf(1, flush).join).toBeUndefined();
    expect(slotOf(1, { ...flush, active: 1, laidOut: 1, split }).join).toBe("right");
  });

  test("only a card has a bar atop it, hidden or not", () => {
    expect([3, 1].map((id) => slotOf(id, context({ barAtop: true })).bar)).toEqual([true, true]);
    expect(slotOf(3, context({ barAtop: true, bare: true }))).toMatchObject({ bar: false, surface: "bare" });
  });
});
