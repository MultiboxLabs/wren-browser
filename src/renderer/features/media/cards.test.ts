import { describe, expect, test } from "bun:test";
import { cardsOf, COME_AFTER, GO_AFTER, type Kept, nextDue, nextKept, onScreen, withStopped } from "./cards";

const media = (tab: number, playing = true, pictureInPicture = false) => ({ tab, playing, pictureInPicture });
const none = new Set<number>();
const open = new Set([1, 2, 3]);
const unseen = { seen: none, open };
const tabs = (kept: readonly Kept[]) => kept.map(({ media }) => media.tab);

describe("onScreen", () => {
  const split = { id: "s", first: 2, second: 3, ratio: 0.5, stacked: false };

  test("is the active tab and the other of its split", () => {
    expect(onScreen({ active: 1, selected: 1, splits: [split] })).toEqual(new Set([1]));
    expect(onScreen({ active: 3, selected: 3, splits: [split] })).toEqual(new Set([2, 3]));
  });

  test("is a peek, the tab behind it and the other of its split", () => {
    expect(onScreen({ active: 9, selected: 2, splits: [split] })).toEqual(new Set([9, 2, 3]));
  });

  test("is nothing in an empty space", () => {
    expect(onScreen({ active: null, selected: null, splits: [] })).toEqual(new Set());
  });
});

describe("nextKept", () => {
  test("keeps what plays out of sight, and not what is seen or was paused", () => {
    expect(tabs(nextKept([], [media(1), media(2), media(3, false)], { seen: new Set([1]), open }, 0))).toEqual([2]);
  });

  test("keeps one that is paused, until its tab is seen", () => {
    const kept = nextKept([], [media(1)], unseen, 0);
    const paused = nextKept(kept, [media(1, false)], unseen, 10);
    expect(paused).toEqual([{ media: media(1, false), since: 0, gone: null, stopped: false }]);
    expect(nextKept(paused, [media(1, false)], { seen: new Set([1]), open }, 20)).toEqual([]);
  });

  test("puts the one that last started to play at the end", () => {
    let kept = nextKept([], [media(1)], unseen, 0);
    kept = nextKept(kept, [media(1), media(2)], unseen, 1);
    expect(tabs(kept)).toEqual([1, 2]);
    kept = nextKept(kept, [media(1, false), media(2)], unseen, 2);
    expect(tabs(kept)).toEqual([1, 2]);
    kept = nextKept(kept, [media(1), media(2)], unseen, 3);
    expect(tabs(kept)).toEqual([2, 1]);
  });

  test("keeps the same card through a moment with no media", () => {
    const kept = nextKept([], [media(1)], unseen, 0);
    const between = nextKept(kept, [], unseen, 500);
    expect(cardsOf(between, 500)).toEqual([media(1)]);
    const next = nextKept(between, [media(1)], unseen, 900);
    expect(next).toEqual(kept);
  });

  test("lets a card go once its media has been gone a while", () => {
    const between = nextKept(nextKept([], [media(1)], unseen, 0), [], unseen, 500);
    expect(cardsOf(between, 500 + GO_AFTER)).toEqual([]);
    expect(nextKept(between, [], unseen, 500 + GO_AFTER)).toEqual([]);
    const back = nextKept(between, [media(1)], unseen, 5000);
    expect(back[0]?.since).toBe(5000);
  });

  test("lets a card go with its media once it was stopped, and not before", () => {
    const stopped = withStopped(nextKept([], [media(1), media(2)], unseen, 0), 1, true);
    expect(cardsOf(stopped, 500)).toEqual([media(1), media(2)]);
    const paused = nextKept(stopped, [media(1, false), media(2)], unseen, 500);
    expect(cardsOf(nextKept(paused, [], unseen, 510), 510)).toEqual([media(2)]);
  });

  test("lets a card go at once if it is stopped between two tracks", () => {
    const between = nextKept(nextKept([], [media(1)], unseen, 0), [], unseen, 500);
    expect(cardsOf(withStopped(between, 1, true), 600)).toEqual([]);
  });

  test("waits between tracks again once stopped media has been played again", () => {
    const stopped = withStopped(nextKept([], [media(1)], unseen, 0), 1, true);
    const paused = nextKept(stopped, [media(1, false)], unseen, 500);
    const again = nextKept(paused, [media(1)], unseen, 600);
    expect(cardsOf(nextKept(again, [], unseen, 700), 700)).toEqual([media(1)]);
  });

  test("lets it go at once if its tab is seen or closed, or had no card yet", () => {
    const kept = nextKept([], [media(1)], unseen, 0);
    expect(nextKept(kept, [], { seen: new Set([1]), open }, 500)).toEqual([]);
    expect(nextKept(kept, [], { seen: none, open: none }, 500)).toEqual([]);
    expect(nextKept(kept, [], unseen, COME_AFTER - 1)).toEqual([]);
  });
});

describe("cardsOf", () => {
  test("waits a moment before a card comes", () => {
    const kept = nextKept([], [media(1)], unseen, 100);
    expect(cardsOf(kept, 100 + COME_AFTER - 1)).toEqual([]);
    expect(cardsOf(kept, 100 + COME_AFTER)).toEqual([media(1)]);
  });

  test("gives a video in Picture in Picture a card only once that closes, paused or not", () => {
    const inWindow = media(1, false, true);
    const kept = nextKept([], [inWindow], unseen, 0);
    expect(cardsOf(kept, COME_AFTER)).toEqual([]);
    const closed = media(1, false);
    expect(cardsOf(nextKept(kept, [closed], unseen, 900), 900)).toEqual([closed]);
  });
});

describe("nextDue", () => {
  test("is when a card comes, then none until its media is gone, then when it goes", () => {
    const kept = nextKept([], [media(1)], unseen, 100);
    expect(nextDue(kept, 150)).toBe(COME_AFTER - 50);
    expect(nextDue(kept, 100 + COME_AFTER)).toBeNull();
    const between = nextKept(kept, [], unseen, 500);
    expect(nextDue(between, 600)).toBe(GO_AFTER - 100);
    expect(nextDue(between, 500 + GO_AFTER)).toBeNull();
  });
});
