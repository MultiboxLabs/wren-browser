import { expect, test } from "bun:test";
import { type Card, type Frame, linkAt, travelOf } from "./bend";

const box = { width: 1000, height: 800 };
const card = { left: 90, top: 10, width: 820, height: 780, corner: 6 };
const lowerLink = linkAt(box, 770, 780);
const upperLink = { ...lowerLink, top: card.top };
const middle = linkAt(box, box.width / 2, box.height / 2);
const rows = [0, 0.25, 0.5, 0.75, 1];
const directions = ["enter", { closeFrom: 1 }] as const;

function expectRect(frame: Frame, rect: Card) {
  for (const v of rows) {
    expect(frame.row(v)).toEqual({ left: rect.left, width: rect.width, y: rect.top + v * rect.height });
  }
}

test("the link stays inside the canvas and under the pointer at every corner", () => {
  for (const x of [0, box.width]) {
    for (const y of [0, box.height]) {
      const link = linkAt(box, x, y);
      expect(link.left).toBe(x === 0 ? 0 : box.width - link.width);
      expect(link.top).toBe(y === 0 ? 0 : box.height - link.height);
    }
  }
  expect(middle.left + middle.width / 2).toBe(box.width / 2);
  expect(middle.top + middle.height / 2).toBe(box.height / 2);
});

test("both directions meet the exact link and card bounds", () => {
  const entry = travelOf(card, lowerLink, "enter");
  const exit = travelOf(card, lowerLink, { closeFrom: 1 });
  for (const frame of [entry.at(0), exit.at(exit.duration)]) {
    expectRect(frame, lowerLink);
    expect(frame.opacity).toBe(0);
  }
  for (const frame of [entry.at(entry.duration), exit.at(0)]) {
    expectRect(frame, card);
    expect(frame.corner).toEqual({ top: card.corner, bottom: card.corner });
    expect(frame.opacity).toBe(1);
  }
});

test("page rows stay evenly spaced inside the moving frame", () => {
  for (const link of [upperLink, lowerLink]) {
    for (const motion of directions) {
      const trip = travelOf(card, link, motion);
      for (const t of [0.04, 0.1, 0.2]) {
        const { row } = trip.at(t);
        const first = row(0).y;
        const last = row(1).y;
        expect(last).toBeGreaterThan(first);
        for (const v of rows) expect(row(v).y).toBeCloseTo(first + v * (last - first));
      }
    }
  }
});

test("top and bottom links mirror the curve", () => {
  const up = travelOf(card, upperLink, "enter").at(0.1);
  const down = travelOf(card, lowerLink, "enter").at(0.1);
  for (const v of rows) {
    expect(up.row(v).left).toBeCloseTo(down.row(1 - v).left);
    expect(up.row(v).y + down.row(1 - v).y).toBeCloseTo(2 * card.top + card.height);
  }
});

test("links along the top soften the bend near either side and keep the same height and fade", () => {
  const range = card.width - upperLink.width;
  const linkAt = (fraction: number) => ({ ...upperLink, left: card.left + fraction * range });
  const taper = (frame: Frame) => frame.row(1).width - frame.row(0).width;
  for (const motion of directions) {
    const sample = (fraction: number) => travelOf(card, linkAt(fraction), motion);
    const centre = sample(0.5);
    const left = sample(0.05);
    const right = sample(0.95);
    const time = motion === "enter" ? 0.1 : 0.09;
    const full = taper(centre.at(time));
    const reduced = taper(right.at(time));
    expect(taper(sample(0.75).at(time))).toBeCloseTo(full);
    expect(reduced).toBeGreaterThan(0);
    expect(reduced).toBeLessThan(full / 2);
    for (const t of [0.02, time, 0.18]) {
      const a = left.at(t);
      const b = right.at(t);
      const reference = centre.at(t);
      expect(b.opacity).toBe(reference.opacity);
      for (const v of rows) {
        expect(b.row(v).y).toBe(reference.row(v).y);
        expect(a.row(v).width).toBeCloseTo(b.row(v).width);
        expect(a.row(v).left + b.row(v).left + b.row(v).width).toBeCloseTo(2 * card.left + card.width);
      }
    }
  }
});

test("the near edge follows through as the far edge settles on entry", () => {
  const entry = travelOf(card, lowerLink, "enter");
  const { row } = entry.at(0.1);
  const far = row(0).left;
  const near = row(1).left;
  expect(far).toBeGreaterThan(card.left);
  expect(near).toBeLessThan(lowerLink.left);
  expect(row(0.5).left).toBeGreaterThan((near + far) / 2);
  const later = entry.at(0.2);
  expect(later.row(0).left).toBeLessThan(far);
  expect(near - later.row(1).left).toBeGreaterThan(far - later.row(0).left);
});

test("an edge shared with the link still moves as the card grows and shrinks", () => {
  const right = card.left + card.width;
  const bottom = card.top + card.height;
  for (const left of [card.left, middle.left, right - middle.width]) {
    for (const top of [card.top, middle.top, bottom - middle.height]) {
      const link = { ...upperLink, left, top };
      const entry = travelOf(card, link, "enter");
      const exit = travelOf(card, link, { closeFrom: 1 });
      for (const { row } of [entry.at(0.16), exit.at(1 / 60), exit.at(0.06)]) {
        expect(row(0).y).toBeGreaterThan(card.top);
        expect(row(1).y).toBeLessThan(bottom);
        for (const v of rows) {
          const line = row(v);
          expect(line.left).toBeGreaterThan(card.left);
          expect(line.left + line.width).toBeLessThan(right);
        }
      }
      expectRect(entry.at(0), link);
      expectRect(exit.at(exit.duration), link);
    }
  }
});

test("the page moves towards an outer corner throughout dismissal", () => {
  const link = linkAt(box, 0, 0);
  const exit = travelOf(card, link, { closeFrom: 1 });
  let last = exit.at(0);
  for (const t of [1 / 60, 0.06, 0.12, 0.2, exit.duration]) {
    const frame = exit.at(t);
    expect(frame.row(0.5).y).toBeLessThan(last.row(0.5).y);
    for (const v of rows) {
      const { left, y } = frame.row(v);
      expect(left).toBeLessThan(last.row(v).left);
      expect(left).toBeGreaterThanOrEqual(0);
      expect(y).toBeGreaterThanOrEqual(0);
    }
    last = frame;
  }
  expectRect(last, link);
});

test("the bend continues to the edges and the two ends settle together", () => {
  for (const top of [upperLink.top, lowerLink.top]) {
    const edge = { ...middle, top };
    const inside = { ...middle, top: top + (middle.top - top) / 4 };
    const gap = (frame: Frame) => Math.abs(frame.row(0).width - frame.row(1).width) / (card.width - edge.width);
    for (const motion of directions) {
      const trip = travelOf(card, edge, motion);
      const inner = travelOf(card, inside, motion);
      expect(gap(inner.at(0.09))).toBeGreaterThan(0.2);
      expect(gap(trip.at(0.09))).toBeGreaterThanOrEqual(gap(inner.at(0.09)));
      // Around 90% open the two ends should be within 5% of each other.
      const settling = trip.at(motion === "enter" ? 0.21 : 0.026);
      expect(gap(settling)).toBeLessThan(0.05);
    }
  }
});

test("on exit the page immediately moves towards an interior link while the sides bend", () => {
  for (const top of [160, 620]) {
    const link = { ...middle, top };
    const { open, row } = travelOf(card, link, { closeFrom: 1 }).at(1 / 60);
    expect(open).toBeLessThan(1);
    const toLink = link.top + link.height / 2 - (card.top + card.height / 2);
    const progress = (row(0.5).y - (card.top + card.height / 2)) / toLink;
    expect(progress).toBeGreaterThan(0.9 * (1 - open));
    expect(row(1).y - row(0).y).toBeCloseTo(link.height + (card.height - link.height) * open);
    expect(Math.max(row(0).width, row(1).width)).toBeLessThan(card.width);
    expect(row(0).width).not.toBeCloseTo(row(1).width);
  }
});

test("the closing page stays opaque until its widest row is nearly back at the link", () => {
  for (const link of [middle, upperLink, linkAt(box, 0, 0)]) {
    const exit = travelOf(card, link, { closeFrom: 1 });
    let opacity = 1;
    for (let t = 0; t < exit.duration; t += 1 / 120) {
      const frame = exit.at(t);
      const width = Math.max(frame.row(0).width, frame.row(1).width);
      if (width > link.width + 0.1 * (card.width - link.width)) expect(frame.opacity).toBe(1);
      expect(frame.opacity).toBeLessThanOrEqual(opacity);
      opacity = frame.opacity;
    }
    expect(opacity).toBeLessThan(0.01);
  }
});

test("early dismissal preserves the bend, corners and opacity at the turn", () => {
  const entry = travelOf(card, upperLink, "enter");
  const full = travelOf(card, upperLink, { closeFrom: 1 });
  const extraHeight = (frame: Frame) => frame.row(1).y - frame.row(0).y - upperLink.height;
  for (const t of [0, 0.02, 0.08, 0.2]) {
    const before = entry.at(t);
    const turn = travelOf(card, upperLink, { closeFrom: before.open });
    const after = turn.at(0);
    expect(after.corner).toEqual(before.corner);
    expect(after.opacity).toBe(before.opacity);
    for (const v of rows) expect(after.row(v)).toEqual(before.row(v));
    expect(turn.duration).toBeLessThan(full.duration);
    expect(turn.at(turn.duration).open).toBe(0);
    if (t === 0) {
      expect(turn.duration).toBe(0);
      continue;
    }
    const midway = turn.at(turn.duration / 2);
    expect(midway.open).toBeLessThan(before.open);
    // The page can move as a whole, but its remaining height shrinks
    // in proportion to the distance left at the turn.
    expect(extraHeight(midway)).toBeCloseTo(extraHeight(before) * (midway.open / before.open));
  }
});

test("links halfway down the card keep both sides straight", () => {
  for (const left of [0, middle.left, lowerLink.left]) {
    const { row } = travelOf(card, { ...middle, left }, "enter").at(0.1);
    expect(row(0).left).toBe(row(1).left);
    expect(row(0).width).toBe(row(1).width);
  }
});

test("Reduced Motion fades the capture in place", () => {
  const fade = travelOf(card, upperLink, "fade");
  for (const fraction of [0, 0.5, 1]) {
    const frame = fade.at(fade.duration * fraction);
    expectRect(frame, card);
    expect(frame.opacity).toBe(1 - fraction);
  }
});
