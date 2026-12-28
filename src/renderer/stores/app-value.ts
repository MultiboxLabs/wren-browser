// One owner for each value the app keeps, such as whether the window is full
// screen: asked for once, however many parts of the page read it, and
// followed for as long as the page is there. So every reader has the same
// value, and one drawn later has it from its first frame.

import { useSyncExternalStore } from "react";
import { follow, hasApp } from "@/ipc";
import { logFailure } from "@/utils/log";

/** A value kept for the whole page, which `useKept` reads. */
export type Kept<T> = {
  get: () => T;
  /** Tells what reads it, unless it is the `same` as it was. */
  set: (value: T) => void;
  subscribe: (listener: () => void) => () => void;
};

/** Keeps a value for the whole page, `initial` until it is set. One `same` as the last is kept as that. */
export function kept<T>(initial: T, same: (was: T, next: T) => boolean = Object.is): Kept<T> {
  let value = initial;
  const listeners = new Set<() => void>();
  return {
    get: () => value,
    set: (next) => {
      if (same(value, next)) return;
      value = next;
      for (const listener of listeners) listener();
    },
    subscribe: (listener) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    }
  };
}

type Source<T> = {
  /** Asks the app for it. What stands in for an answer that fails is a `catch` here. */
  ask: () => Promise<T>;
  /** Hears it whenever it changes, if it can. */
  listen?: (listener: (value: T) => void) => () => void;
  /** What it is until the app has said, and with no app. */
  initial: T;
  same?: (was: T, next: T) => boolean;
  /** Hears why the app couldn't answer, which is logged unless it is expected (`noBrowserYet`). */
  failed?: (error: unknown) => void;
};

/**
 * Keeps a value the app keeps: asked for and followed (`follow`) from when it
 * is first read, or `start`ed if that is sooner, and never let go. With no
 * `app` to ask, it stays as it is.
 */
export function appValue<T>(
  { ask, listen = () => () => {}, initial, same, failed = logFailure }: Source<T>,
  app = hasApp
): Kept<T> & { start: () => void } {
  const value = kept(initial, same);
  let started = !app;
  const start = () => {
    if (started) return;
    started = true;
    follow(ask, listen, value.set, failed);
  };
  return {
    ...value,
    start,
    subscribe: (listener) => {
      start();
      return value.subscribe(listener);
    }
  };
}

/** A kept value, or what `select` takes of it, which must be the same as long as that is. Drawn again as it changes. */
export function useKept<T>(value: Kept<T>): T;
export function useKept<T, S>(value: Kept<T>, select: (value: T) => S): S;
export function useKept<T, S>(value: Kept<T>, select?: (value: T) => S): T | S {
  return useSyncExternalStore(value.subscribe, () => (select ? select(value.get()) : value.get()));
}
