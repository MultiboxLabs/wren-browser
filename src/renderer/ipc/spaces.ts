/** A theme's primary colour, as HSB in Display P3, each part 0–1. */
export type Hsb = { hue: number; saturation: number; brightness: number };

/** How a space is coloured. Its other colours are derived from the primary. */
export type SpaceTheme = {
  primary: Hsb;
  /** 1–3. */
  colors: number;
  wheel: "complimentary" | "analogous";
  appearance: "auto" | "light" | "dark";
  /** 0–1. */
  intensity: number;
  /** 0–1, in steps of 0.05. */
  noise: number;
  texture: "grain" | "sand" | "denim" | "tweed";
};

/** What a space is made with. `icon` is `lucide:` and an icon's name, or an emoji. */
export type NewSpace = { name: string; icon: string; theme: SpaceTheme };

/** A space, which belongs to a profile. */
export type SpaceEntry = NewSpace & { id: number; profile: string };

/** An item of a space's menu, each the page's to do. */
export type SpaceMenuChoice =
  "change-space-icon" | "rename-space" | "edit-space-theme" | "manage-spaces" | "delete-space";

export const spaces = {
  /** Every space, of any profile, in the user's order. */
  list: () => wren.invoke<SpaceEntry[]>("spaces.list"),
  /** Adds one after every other, and answers with it. */
  create: (profile: string, space: NewSpace) => wren.invoke<SpaceEntry>("spaces.create", { profile, ...space }),
  /** Changes what is given, and answers with the space as it is now. */
  update: (id: number, change: Partial<NewSpace>) => wren.invoke<SpaceEntry>("spaces.update", { id, ...change }),
  /** Moves one to `index` among every space; past the last puts it last. */
  move: (id: number, index: number) => wren.invoke<null>("spaces.move", { id, index }),
  /** Fails for the app's last space; a profile can be left with none. */
  delete: (id: number) => wren.invoke<null>("spaces.delete", id),
  /** Shows a space's context menu at a point in the page; answers with what is chosen, for the page to do. */
  menu: (x: number, y: number) => wren.invoke<SpaceMenuChoice | null>("spaces.menu", { x, y }),
  /** The spaces changed, here or in another window: read them again. */
  onChanged: (listener: () => void) => wren.on<null>("spaces.changed", listener)
};
