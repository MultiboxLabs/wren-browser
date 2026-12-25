import { describe, expect, test } from "bun:test";
import { cardsOf, COME_AFTER, GO_AFTER, type Kept, nextKept, onScreen, positionAt } from "./media";

const media = (tab: number, playing = true, pictureInPicture = false) => ({ tab, playing, pictureInPicture });
const none = new Set<number>();
const open = new Set([1, 2, 3]);
const tabs = (kept: readonly Kept[]) => kept.map(({ tab }) => tab);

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
    expect(tabs(nextKept([], [media(1), media(2), media(3, false)], new Set([1]), open, 0))).toEqual([2]);
  });

  test("keeps one that is paused, until its tab is seen", () => {
    const kept = nextKept([], [media(1)], none, open, 0);
    const paused = nextKept(kept, [media(1, false)], none, open, 10);
    expect(paused).toEqual([{ tab: 1, since: 0, media: media(1, false), gone: null }]);
    expect(nextKept(paused, [media(1, false)], new Set([1]), open, 20)).toEqual([]);
  });

  test("puts the one that last started to play at the end", () => {
    let kept = nextKept([], [media(1)], none, open, 0);
    kept = nextKept(kept, [media(1), media(2)], none, open, 1);
    expect(tabs(kept)).toEqual([1, 2]);
    kept = nextKept(kept, [media(1, false), media(2)], none, open, 2);
    expect(tabs(kept)).toEqual([1, 2]);
    kept = nextKept(kept, [media(1), media(2)], none, open, 3);
    expect(tabs(kept)).toEqual([2, 1]);
  });

  test("keeps the same card through a moment with no media", () => {
    const kept = nextKept([], [media(1)], none, open, 0);
    const between = nextKept(kept, [], none, open, 500);
    expect(cardsOf(between, 500)).toEqual([media(1)]);
    const next = nextKept(between, [media(1)], none, open, 900);
    expect(next).toEqual(kept);
  });

  test("lets a card go once its media has been gone a while", () => {
    const between = nextKept(nextKept([], [media(1)], none, open, 0), [], none, open, 500);
    expect(cardsOf(between, 500 + GO_AFTER)).toEqual([]);
    expect(nextKept(between, [], none, open, 500 + GO_AFTER)).toEqual([]);
    const back = nextKept(between, [media(1)], none, open, 5000);
    expect(back[0]?.since).toBe(5000);
  });

  test("lets it go at once if its tab is seen or closed, or had no card yet", () => {
    const kept = nextKept([], [media(1)], none, open, 0);
    expect(nextKept(kept, [], new Set([1]), open, 500)).toEqual([]);
    expect(nextKept(kept, [], none, none, 500)).toEqual([]);
    expect(nextKept(kept, [], none, open, COME_AFTER - 1)).toEqual([]);
  });
});

describe("cardsOf", () => {
  test("waits a moment before a card comes", () => {
    const kept = nextKept([], [media(1)], none, open, 100);
    expect(cardsOf(kept, 100 + COME_AFTER - 1)).toEqual([]);
    expect(cardsOf(kept, 100 + COME_AFTER)).toEqual([media(1)]);
  });

  test("gives a video in Picture in Picture a card only once that closes, paused or not", () => {
    const inWindow = media(1, false, true);
    const kept = nextKept([], [inWindow], none, open, 0);
    expect(cardsOf(kept, COME_AFTER)).toEqual([]);
    const closed = media(1, false);
    expect(cardsOf(nextKept(kept, [closed], none, open, 900), 900)).toEqual([closed]);
  });
});

describe("positionAt", () => {
  const position = { at: 1000, duration: 5000, rate: 2, seekable: true };

  test("moves on by the rate since it was heard, to the end", () => {
    expect(positionAt({ position, heardAt: 100 }, 600)).toBe(2000);
    expect(positionAt({ position, heardAt: 100 }, 60_000)).toBe(5000);
    expect(positionAt({ position: { ...position, rate: 0 }, heardAt: 100 }, 600)).toBe(1000);
    expect(positionAt({ position: null, heardAt: 100 }, 600)).toBeNull();
  });
});
