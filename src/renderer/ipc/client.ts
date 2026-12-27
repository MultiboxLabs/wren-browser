// The pages' side of the calls the main process answers and the messages it
// sends. Generated from the `contract!` of each file in src/main/ipc/ by
// scripts/generate/ipc.ts: change it there, and run `bun run codegen:ipc`.

import type { Link } from "./link";

/** Why some or all of a source's data could not be read yet. */
export type AccessNeeded = "fullDiskAccess" | "browserOpen";

/** The ad blocker in a profile, as Chromium has it. */
export type AdBlock = {
  enabled: boolean;
  /**
   * The user may turn it on or off: not while policy keeps it as it is,
   * nor while Chromium turned it off for a reason of its own.
   */
  canChange: boolean;
};

/** A profile's ad blocker as it is now: null while it has none. */
export type AdBlockChange = { profileId: string; adBlock: AdBlock | null };

/** The find open in the active tab, as the page's bar shows it. */
export type FindBar = {
  /** The string it looks for. */
  query: string;
  /**
   * The matches of it in the page, and the current one, from 1; 0 for
   * none current. Both -1 before a result for the string.
   */
  count: number;
  active: number;
  /** Chromium is still counting: the numbers may change. */
  counting: boolean;
};

/** A find opening, or asked for again while open. */
export type FindShown = {
  /**
   * The tab it is on: the bar shows with that tab only, not with the
   * other side of a split when that becomes the active one.
   */
  tab: number | null;
  /** The string the bar has: the page's selection, or the last one found. */
  query: string;
  /**
   * The user asked for it, and the field takes the keyboard; not so
   * when a tab with a find comes back, which opens it unasked.
   */
  focus: boolean;
};

export type Landing = { kind: "this" } | { kind: "existing"; id: string } | { kind: "new"; name: string };

/** Where the page is. */
export type MigrateContext = {
  /** Its tab is incognito, where nothing is brought over. */
  incognito: boolean;
  /** The profile its tab is in; an incognito tab's original. */
  profile: WrenProfile | null;
  /** Every profile there is, which the user's other profiles may land in. */
  profiles: Array<WrenProfile>;
};

/** What the user chose to bring over. */
export type MigratePlan = {
  source: string;
  profiles: Array<PlanProfile>;
  things: Array<Thing>;
  /** The extensions chosen, by ID. */
  extensions: Array<string>;
};

/**
 * The run, as the page shows it: one at a time, kept by the app, not the
 * page.
 */
export type MigrateRun = {
  source: string;
  things: Array<ThingProgress>;
  /** Every thing has landed or failed. */
  finished: boolean;
  /**
   * It stopped before bringing anything: the source could not be read,
   * or a profile could not be opened or made.
   */
  stopped: boolean;
};

/**
 * A browser installed with a real profile, as the page lists it; or one
 * whose profiles macOS keeps from Wren, with none until the user allows it.
 */
export type MigrateSource = {
  id: string;
  name: string;
  /** Its app's icon's ID (`iconUrl`). */
  icon: string;
  /** It keeps spaces, with their pinned tabs, which come over as Wren's. */
  keepsSpaces: boolean;
  profiles: Array<SourceProfile>;
  /** Why its profiles could not be read. */
  access?: AccessNeeded;
};

/** Where one thing of a run is. */
export type MigrateStage = "waiting" | "flying" | "landed" | "failed";

/** A source's profile the user chose, and where it lands. */
export type PlanProfile = { id: string; landing: Landing };

/** One of a source's real profiles. */
export type SourceProfile = {
  id: string;
  name: string;
  /**
   * Where it lands unless the user says otherwise: a new profile of its
   * name, or the one it came into before.
   */
  landing: Landing;
  /** Its picture's ID (`iconUrl`), if it has one. */
  picture?: string;
};

/** How many spaces a source keeps, and their pins. */
export type SpaceCount = {
  spaces: number;
  /** Pins, the favourites and those in folders too. */
  pins: number;
};

/** An extension of the source's from the Chrome Web Store. */
export type StoreExtension = {
  id: string;
  name: string;
  /** Its icon's ID (`iconUrl`); empty if it has none. */
  icon: string;
  /** It is on in the source, so it is chosen to start with. */
  enabled: boolean;
};

/**
 * What a profile has, as the page takes it: a thing it has none of is
 * left out.
 */
export type Survey = {
  spaces?: SurveyedSpaces;
  bookmarks?: number;
  /** Pages visited in the past 90 days. */
  history?: number;
  /** Sites signed in to. */
  cookies?: number;
  extensions?: Array<StoreExtension>;
  /** Why the rest could not be read. */
  access?: AccessNeeded;
};

/** A profile's spaces as the page takes them. */
export type SurveyedSpaces = "locked" | SpaceCount;

export type Thing = "spaces" | "bookmarks" | "history" | "cookies" | "extensions";

/** How far one thing has come. */
export type ThingProgress = {
  thing: Thing;
  state: MigrateStage;
  done: number;
  total: number;
  /** What the user should know: why it failed, or what was left out. */
  note?: string;
};

/** A profile of the user's in Wren. */
export type WrenProfile = { id: string; name: string };

export const adBlock = {
  /**
   * The profile's ad blocker, or null while it has none (it installs as the
   * profile first loads). A profile with no window is loaded to be asked.
   */
  get: (profileId: string) => wren.invoke<AdBlock | null>("adBlock.get", { profileId }),
  /**
   * Turns it on or off, and answers with it after. Fails while it can't be
   * changed.
   */
  set: (profileId: string, enabled: boolean) => wren.invoke<AdBlock | null>("adBlock.set", { profileId, enabled }),
  /**
   * A profile's ad blocker changed, here, in another window, or on
   * Chromium's extensions page.
   */
  onChanged: (listener: (value: AdBlockChange) => void) => wren.on<AdBlockChange>("adBlock.changed", listener)
};

export const find = {
  /**
   * The find open in the active tab, or null while none is. Chromium
   * decides when one opens, and when it ends.
   */
  state: () => wren.invoke<FindBar | null>("find.state", {}),
  /** The find opened, ended, or changed: its string, or its matches. */
  onState: (listener: (value: FindBar | null) => void) => wren.on<FindBar | null>("find.state", listener),
  /**
   * A find opened (⌘F, Find Next), or was asked for again while open.
   * Heard before `onState` has the bar.
   */
  onShow: (listener: (value: FindShown) => void) => wren.on<FindShown>("find.show", listener),
  /**
   * As typing in Chrome's bar: its matches are counted and highlighted, and
   * the first after the current one becomes current. "" clears them.
   */
  set: (text: string) => wren.invoke<null>("find.set", { text }),
  /** To the next match or the previous one, wrapping at the ends. */
  step: (backwards: boolean) => wren.invoke<null>("find.step", { backwards }),
  /**
   * Ends the find, the current match left selected, and gives the active
   * tab's page the keyboard back. `activate` clicks the match, a link, as
   * Control-Return does.
   */
  end: (activate: boolean) => wren.invoke<null>("find.end", { activate })
};

/** `migrate`'s calls, made through `link`. */
export const migrateCalls = (link: Link) => ({
  /** Where the page is. */
  context: () => link.invoke<MigrateContext>("migrate.context", {}),
  /**
   * The browsers installed that have a real profile, or whose profiles
   * macOS keeps from Wren, by name.
   */
  sources: () => link.invoke<Array<MigrateSource>>("migrate.sources", {}),
  /** What one of a source's profiles has. */
  survey: (source: string, profile: string) => link.invoke<Survey>("migrate.survey", { source, profile }),
  /** Starts bringing it over; it fails while another run is going. */
  start: (plan: MigratePlan) => link.invoke<MigrateRun>("migrate.start", { plan }),
  /** The run going or last finished, if there is one. */
  run: () => link.invoke<MigrateRun | null>("migrate.run", {}),
  /** The run moved on. */
  onProgress: (listener: (value: MigrateRun) => void) => link.on<MigrateRun>("migrate.progress", listener),
  /**
   * Opens the system's settings where the user lets Wren read what macOS
   * keeps from it.
   */
  openAccessSettings: () => link.invoke<null>("migrate.openAccessSettings", {})
});

export type MigrateCalls = ReturnType<typeof migrateCalls>;
