import type {
  Pins,
  PinsNewFolder,
  PinsPage,
  PinsPin,
  PinsPinSide,
  PinsRename,
  PinsSetOpen,
  PinsUsed
} from "./types.generated";

/** A page a pin opens on, as it was when last seen; `favicon` is an icon ID (iconUrl). */
export type PinPage = PinsPage;

/** A tab, a split or a folder the user keeps: a favourite, or one of a space's pins. */
export type Pin = PinsPin;

export type PinFolder = Extract<Pin, { kind: "folder" }>;

export type { Pins };

/** A pin's last use, as `lastActive`. */
export type PinUsed = PinsUsed;

export const pins = {
  /** A space's favourites and pins; null for the favourites of the profile a window on one shows. */
  list: (space: number | null) => wren.invoke<Pins>("pins.list", space),
  /** Pins changed, here or in another window: read them again. */
  onChanged: (listener: () => void) => wren.on<null>("pins.changed", listener),
  /** Hears that only a pin's last use changed, as its tab was switched to or from: nothing need be read again. */
  onUsed: (listener: (used: PinUsed) => void) => wren.on<PinUsed>("pins.used", listener),
  /** Makes a folder named "New Folder" among a space's pins, at `index` (null: last), and answers its ID. */
  newFolder: (space: number, parent: number | null, index: number | null) =>
    wren.invoke<number>("pins.newFolder", { space, parent, index } satisfies PinsNewFolder),
  /** Names a pin; null lets a tab or a split go by its page's title again. A folder keeps a name. */
  rename: (id: number, name: string | null) => wren.invoke<null>("pins.rename", { id, name } satisfies PinsRename),
  /** Opens a pin in the window's space, or selects its tab if it is open. */
  open: (id: number) => wren.invoke<null>("pins.open", id),
  /** Takes an open pin's tab on `side` back to the pin's page. */
  back: (id: number, side: number) => wren.invoke<null>("pins.back", { id, side } satisfies PinsPinSide),
  /** Closes an open pin's tabs, leaving it unopened. */
  close: (id: number) => wren.invoke<null>("pins.close", id),
  /** Opens a folder, or closes it. */
  setOpen: (id: number, open: boolean) => wren.invoke<null>("pins.setOpen", { id, open } satisfies PinsSetOpen),
  /** Deletes a pin, and what is in it if it is a folder, closing their tabs. */
  delete: (id: number) => wren.invoke<null>("pins.delete", id)
};
