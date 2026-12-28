// Timing helpers of the performance run (run.tsx): waiting for frames, or
// for the page to show something, counting the frames that came late, and
// the statistics the run reports.

import type { FramesDrawn, Stats } from "./budgets";

export const nextFrame = () => new Promise<number>((resolve) => requestAnimationFrame(resolve));

/**
 * After the frame that shows what the page has committed: the task after
 * the next frame's callbacks runs once the main thread has drawn it.
 */
export const framePainted = () => new Promise<void>((resolve) => requestAnimationFrame(() => setTimeout(resolve)));

export const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

/** What `found` gives once it gives something, looked for each frame, or a failure after `timeout`. */
export async function frameWhere<T>(found: () => T | null | undefined | false, timeout = 10_000): Promise<T> {
  const end = performance.now() + timeout;
  for (;;) {
    const value = found();
    if (value) return value;
    if ((await nextFrame()) > end) throw new Error("Timed out waiting for the page.");
  }
}

/** The intervals between the page's frames, over `ms`. */
export async function frameIntervals(ms: number) {
  const intervals: number[] = [];
  let last = await nextFrame();
  for (const end = last + ms; last < end;) {
    const now = await nextFrame();
    intervals.push(now - last);
    last = now;
  }
  return intervals;
}

/**
 * Counts the page's frames until `done` settles, and those that came late,
 * for a display that draws one every `interval` milliseconds: a frame of two
 * intervals or more stands for those it missed. Times each frame's work on
 * the main thread, by a message that is heard once the page has drawn it.
 * `each` is called with each frame's time, to move something by it.
 */
export async function countFrames(
  done: Promise<unknown>,
  interval: number,
  each?: (now: number) => void
): Promise<FramesDrawn> {
  const work: number[] = [];
  const drawn = new MessageChannel();
  drawn.port1.onmessage = ({ data }) => void work.push(performance.now() - data);
  let over = false;
  void done.finally(() => (over = true));
  let frames = 0;
  let dropped = 0;
  let last = await nextFrame();
  while (!over) {
    const now = await nextFrame();
    drawn.port2.postMessage(now);
    each?.(now);
    frames++;
    dropped += Math.max(0, Math.round((now - last) / interval) - 1);
    last = now;
  }
  await done;
  drawn.port1.close();
  return { frames, dropped, work: stats(work) };
}

export function median(values: number[]) {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.floor(sorted.length / 2)] ?? 0;
}

export function stats(values: number[]): Stats {
  const sorted = [...values].sort((a, b) => a - b);
  const at = (fraction: number) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * fraction))] ?? 0;
  return { count: sorted.length, p50: at(0.5), p95: at(0.95), max: sorted[sorted.length - 1] ?? 0 };
}
