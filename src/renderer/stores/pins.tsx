// The favourites and pins the window's spaces show, as the app keeps them
// (`Pins`). Every space's are read up front, so a space the window
// switches to shows its own at once, however long the app takes to answer;
// and all are read again whenever any window changes any. A pin's last use,
// which changes as its tab is switched to or from, and its pages' looks, which
// change with its tab's title, are changed where they are kept, without reading
// anything again.

import { createContext, type ReactNode, useEffect, useState, useSyncExternalStore } from "react";
import { hasApp, type Pin, type PinLook, type Pins, type PinUsed, pins as pinsIpc, type WindowProfile } from "@/ipc";
import { logFailure, logFailureThen } from "@/utils/log";
import { useProvided } from "./provided";
import { NEW_SPACE, type Space } from "./space-look";
import { useSpaceList, useWindowSpace } from "./window-space";

type PinFolder = Extract<Pin, { kind: "folder" }>;
type PinOfPages = Exclude<Pin, PinFolder>;

const NONE: Pins = { favorites: [], pinned: [] };

/** Whose pins: a space's, or null for the favourites of the profile a window on one shows. */
type Owner = number | null;

/** `items` with `folder` opened or closed, wherever it is among them. */
const withOpen = (items: Pin[], folder: number, open: boolean): Pin[] =>
  items.map((item) =>
    item.kind !== "folder"
      ? item
      : item.id === folder
        ? { ...item, open }
        : { ...item, items: withOpen(item.items, folder, open) }
  );

/** `items` with pin `id` as `change` makes it, wherever it is among them; `items` itself if it isn't, or is the same. */
export function withPin(items: Pin[], id: number, change: (pin: PinOfPages) => PinOfPages): Pin[] {
  let changed = false;
  const next = items.map((item) => {
    const updated =
      item.kind === "folder"
        ? withFolderItems(item, withPin(item.items, id, change))
        : item.id === id
          ? change(item)
          : item;
    if (updated !== item) changed = true;
    return updated;
  });
  return changed ? next : items;
}

/** `folder` with `items`, or itself if they are its own. */
const withFolderItems = (folder: PinFolder, items: Pin[]): PinFolder =>
  items === folder.items ? folder : { ...folder, items };

/** `pin` last used when `used` says. */
export const withUsed = (pin: PinOfPages, { lastActive }: PinUsed): PinOfPages =>
  pin.lastActive === lastActive ? pin : { ...pin, lastActive };

/** `pin` with its page on `look.side` as `look` says. */
export function withLook(pin: PinOfPages, { side, page }: PinLook): PinOfPages {
  if (pin.kind === "tab") return side === 0 ? { ...pin, page } : pin;
  const [first, second] = pin.pages;
  return { ...pin, pages: side === 0 ? [page, second] : [first, page] };
}

/**
 * The pins read so far, by whose. Each part of the page hears only of its
 * own owner's changing; an answer the same as the last keeps the last, so
 * nothing is drawn again for it.
 */
class PinsStore {
  private read = new Map<Owner, Pins>();
  private listeners = new Set<() => void>();

  get = (owner: Owner) => this.read.get(owner);

  set(owner: Owner, pins: Pins) {
    const kept = this.read.get(owner);
    if (kept && JSON.stringify(kept) === JSON.stringify(pins)) return;
    this.read.set(owner, pins);
    for (const listener of this.listeners) listener();
  }

  /** Keeps pin `id` as `change` makes it, wherever it is read. */
  setPin(id: number, change: (pin: PinOfPages) => PinOfPages) {
    let changed = false;
    for (const [owner, pins] of this.read) {
      const favorites = withPin(pins.favorites, id, change);
      const pinned = withPin(pins.pinned, id, change);
      if (favorites === pins.favorites && pinned === pins.pinned) continue;
      this.read.set(owner, { favorites, pinned });
      changed = true;
    }
    if (changed) for (const listener of this.listeners) listener();
  }

  /** Opens or closes a folder of `owner`'s, as shown, before the app has. */
  setOpen(owner: Owner, folder: number, open: boolean) {
    const pins = this.read.get(owner);
    if (pins) this.set(owner, { ...pins, pinned: withOpen(pins.pinned, folder, open) });
  }

  subscribe = (listener: () => void) => {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  };
}

const PinsContext = createContext<PinsStore | null>(null);

/**
 * Reads the pins of every space the window may show, and keeps them; for a
 * window on a profile, that profile's favourites.
 */
export function PinsProvider({ children }: { children: ReactNode }) {
  const { spaces, profile } = useSpaceList();
  const at = useWindowSpace();
  const [store] = useState(() => new PinsStore());
  // The window's space too, which the app may say before it lists it.
  const ids = spaces.map(({ id }) => id);
  const unlisted = at !== null && at !== NEW_SPACE && !ids.includes(at);
  const owners: Owner[] = profile ? [null] : unlisted ? [...ids, at] : ids;

  // Read again as the spaces change, not as the window switches among them.
  const key = owners.join();
  useEffect(() => {
    if (!hasApp) return;
    let live = true;
    // One reading at a time: changes heard meanwhile ask for one more after
    // it, so a burst of them is read once, and no answer is older than one
    // kept before it.
    let reading = false;
    let again = false;
    const readAll = async () => {
      if (reading) {
        again = true;
        return;
      }
      reading = true;
      do {
        again = false;
        await Promise.all(
          owners.map((owner) => pinsIpc.list(owner).then((pins) => live && store.set(owner, pins), logFailure))
        );
      } while (again && live);
      reading = false;
    };
    void readAll();
    const stops = [
      pinsIpc.onChanged(() => void readAll()),
      pinsIpc.onUsed((used) => store.setPin(used.pin, (pin) => withUsed(pin, used))),
      pinsIpc.onLook((look) => store.setPin(look.pin, (pin) => withLook(pin, look)))
    ];
    return () => {
      live = false;
      stops.forEach((stop) => stop());
    };
  }, [key]);

  return <PinsContext value={store}>{children}</PinsContext>;
}

/**
 * The favourites and pins of `space`; with null, the favourites of the
 * profile a window on one shows; with undefined, none (a made-up space).
 * `read` is false until they are first read. `setFolderOpen` opens a folder
 * or folds it at once, and has the app keep it so; if the app can't, it
 * goes back.
 */
export function usePins(space: Owner | undefined) {
  const store = useProvided(PinsContext, "a PinsProvider");
  const read = useSyncExternalStore(store.subscribe, () => (space === undefined ? undefined : store.get(space)));
  const shown = space === undefined || !hasApp ? NONE : read;

  const setFolderOpen = (folder: number, open: boolean) => {
    if (space === undefined) return;
    store.setOpen(space, folder, open);
    pinsIpc.setOpen(folder, open).catch(logFailureThen(() => store.setOpen(space, folder, !open)));
  };
  return { ...(shown ?? NONE), read: shown !== undefined, setFolderOpen };
}

/** The pins a window draws for `space`: on a `profile`, its favourites; and none for a made-up space. */
export const usePinsOf = (space: Space, profile: WindowProfile | null) =>
  usePins(profile ? null : space.id > 0 ? space.id : undefined);
