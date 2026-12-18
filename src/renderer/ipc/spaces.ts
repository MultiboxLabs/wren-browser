import type {
  DbHsb,
  DbNewSpace,
  DbSpaceChange,
  DbSpaceRow,
  DbSpaceTheme,
  SpacesCreate,
  SpacesMove
} from "./types.generated";

/** A theme's primary colour, as HSB in Display P3, each part 0–1. */
export type Hsb = DbHsb;

/** How a space is coloured. Its other colours are derived from the primary. */
export type SpaceTheme = DbSpaceTheme;

/** What a space is made with. `icon` is `lucide:` and an icon's name, or an emoji. */
export type NewSpace = DbNewSpace;

/** A space, which belongs to a profile. */
export type SpaceEntry = DbSpaceRow;

export const spaces = {
  /** Every space, of any profile, in the user's order. */
  list: () => wren.invoke<SpaceEntry[]>("spaces.list"),
  /** Adds one after every other, and answers with it. */
  create: (profile: string, space: NewSpace) =>
    wren.invoke<SpaceEntry>("spaces.create", { profile, ...space } satisfies SpacesCreate),
  /** Changes what is given, and answers with the space as it is now. */
  update: (id: number, change: Partial<DbSpaceChange>) => wren.invoke<SpaceEntry>("spaces.update", { id, ...change }),
  /** Moves one to `index` among every space; past the last puts it last. */
  move: (id: number, index: number) => wren.invoke<null>("spaces.move", { id, index } satisfies SpacesMove),
  /** Fails for the app's last space; a profile can be left with none. */
  delete: (id: number) => wren.invoke<null>("spaces.delete", id),
  /** The spaces changed, here or in another window: read them again. */
  onChanged: (listener: () => void) => wren.on<null>("spaces.changed", listener)
};
