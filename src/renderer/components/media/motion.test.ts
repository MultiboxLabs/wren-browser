import { expect, test } from "bun:test";
import { comesFrom, goesTo, type Moment, transitionsOf } from "./motion";
import { placeInPile } from "./pile";

const closed: Moment = { open: false, fanning: false, byKey: false, present: true, still: false };

test("a card comes from below its place, and only the front one goes back there", () => {
  const { y } = placeInPile(1, false);
  expect(comesFrom(1, closed).y).toBeGreaterThan(y);
  expect(goesTo(1, closed).y).toBe(y);
  expect(goesTo(0, closed)).toEqual(comesFrom(0, closed));
});

test("with Reduce Motion a card only fades, in its place", () => {
  const still = { ...closed, still: true };
  expect(comesFrom(0, still)).toEqual({ ...placeInPile(0, false), opacity: 0 });
  expect(transitionsOf(still).reach).toEqual({ duration: 0 });
  expect(transitionsOf(still).card).toEqual({
    duration: 0,
    opacity: { duration: expect.any(Number), ease: expect.anything() }
  });
});

test("the fan folds as it opened, and a card that comes or goes moves the rest otherwise", () => {
  const fold = transitionsOf({ ...closed, fanning: true });
  expect(fold).toEqual(transitionsOf({ ...closed, open: true, fanning: true }));
  expect(transitionsOf(closed).card).not.toEqual(fold.card);
});

test("opened by the keyboard, it is there at once", () => {
  const { reach, card } = transitionsOf({ ...closed, open: true, fanning: true, byKey: true });
  expect([reach, card]).toEqual([{ duration: 0 }, { duration: 0, opacity: { duration: 0 } }]);
});
