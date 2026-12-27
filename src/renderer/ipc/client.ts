// The pages' side of the calls the main process answers and the messages it
// sends. Generated from the `contract!` of each file in src/main/ipc/ by
// scripts/generate/ipc.ts: change it there, and run `bun run codegen:ipc`.

import type { Link } from "./link";

/** Why some or all of a source's data could not be read yet. */
export type AccessNeeded = "fullDiskAccess" | "browserOpen";

/**
 * Another tab of one of the window's Browsers became active, the order of its
 * tabs as it was.
 */
export type ActiveChanged = {
  /** The space they are the tabs of, as `BrowserTabs.space`. */
  space: number | null;
  active: number | null;
};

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

/**
 * Where the page's address shows, and Chromium's bubbles hang off: atop the
 * sidebar, or atop the page (each side's, in a split).
 */
export type AddressBar = "sidebar" | "top";

/** How long a tab goes unused before it is archived. */
export type ArchiveAfter = "12h" | "24h" | "7d" | "30d";

/** A tab as the window draws it. */
export type BrowserTab = {
  id: number;
  title: string;
  url: string;
  /** Its favicon's icon ID (`iconUrl`), if it has one. */
  favicon: string | null;
  /**
   * Its page loads, from the start of a navigation to the page's load
   * event, while Chromium would show its spinner and Stop button. An
   * iframe that loads after the page has loaded doesn't count.
   */
  loading: boolean;
  /**
   * How far its page's load has got, in whole percent from 1 to 100 while
   * `loading`, and 0 otherwise.
   */
  progress: number;
  /**
   * Go Back does something: goes back in its history, or returns to the
   * tab that opened it (tabs/back.rs).
   */
  canGoBack: boolean;
  canGoForward: boolean;
  crashed: boolean;
  /** A native Sign in with Apple request is in progress for this page. */
  signingInWithApple: boolean;
  /** Its page captures a window or a screen. */
  capturingScreen: boolean;
  /** Something captures its page, such as a call it is shared to. */
  beingCaptured: boolean;
  /** Its page records from the camera. */
  camera: boolean;
  /** Its page records from the microphone. */
  microphone: boolean;
  /** Its page plays sound, or just did, muted or not. */
  audible: boolean;
  /** Its sound is muted. */
  muted: boolean;
  /** Its group's ID, if it is in one. */
  group: string | null;
  /** Its split's ID, if it is in one. */
  split: string | null;
  /**
   * The name of its row, which it shares with the tabs beside it in a
   * window laid out as a stack (tabs/rows.rs). No other layout reads it.
   */
  row: string;
  /**
   * How wide its page is in it, as a share of its room, once the user has
   * resized it.
   */
  width: number | null;
  /** Where the page draws it. */
  role: TabRole;
  /**
   * What a drag of it to another window names it by; the app renews it as
   * each drag ends (sidebar/items/carry.rs).
   */
  carry: string | null;
};

/**
 * The tabs of one of the window's Browsers, in its order, and which is
 * active.
 */
export type BrowserTabs = {
  /**
   * The Browser's ID, which names its side panel's element; none while
   * the window's space has no Browser.
   */
  browser: number | null;
  /**
   * The space they are the tabs of, so the page never shows them as
   * another's while it switches; a window on a profile's made-up one.
   */
  space: number | null;
  /**
   * They are the tabs of the place in front, which the window shows. The
   * page takes the last tabs said so as the window's, as they come
   * before the window says it is on their space.
   */
  front: boolean;
  tabs: Array<BrowserTab>;
  active: number | null;
  /** The tab whose page has the whole window, if one has. */
  fullScreen: number | null;
  /** The groups of `tabs`, in their order. */
  groups: Array<TabGroup>;
  /** The splits of `tabs`, in their order. */
  splits: Array<TabSplit>;
  /** The pins open in the Browser, each with its tabs. */
  links: Array<PinLink>;
  /** The peeks of `tabs`, in their order. */
  peeks: Array<Peek>;
};

/**
 * What the main menu asks of the canvas of a window laid out as a stack, one
 * way (-1) or the other (1): the row above or below, the tab before or after
 * in the active one's row, or its page narrower or wider.
 */
export type CanvasStep = { step: CanvasStepOf; by: number };

/** What a step on the canvas changes. */
export type CanvasStepOf = "row" | "tab" | "width";

export type Channel = "stable" | "beta" | "dev";

/** Whether Wren is the browser macOS opens web links with. */
export type DefaultBrowser = {
  /** Null while macOS does not say. */
  isDefault: boolean | null;
  /** The user may make it so: not where policy forbids it. */
  canSet: boolean;
};

/**
 * Where an item goes: a place in the sidebar of `space`, or of the window's
 * own place if it names none, as a window on a profile does.
 */
export type Destination = { space: number | null } & (
  | { to: "favorites"; index: number | null }
  | { to: "pinned"; folder: number | null; index: number | null }
  | { to: "tabs"; group: string | null; index: number }
  | { to: "split"; with: ItemRef; side: SplitSide }
);

/**
 * How many favourites go in a row of the sidebar: as many as its width has
 * room for, or a number of the user's.
 */
export type FavoritesPerRow = "auto" | "3" | "4" | "5";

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

/**
 * The icon and theme onboarding chose for the first space; it keeps its own
 * of what was not chosen.
 */
export type FirstSpace = { icon: string | null; theme: SpaceTheme | null };

/**
 * Why Wren always gets a command's key, so that it has no preference to
 * choose.
 */
export type Fixed = "inEveryApp" | "whileHeld";

/** One of Chromium's group colours, as the page has a colour for each. */
export type GroupColor = "grey" | "blue" | "red" | "yellow" | "green" | "pink" | "purple" | "cyan" | "orange";

/** A page Back or Forward leads to. */
export type HistoryPage = {
  /**
   * Its entry in the tab's history, as text: a u64, which a JS number
   * cannot hold. Null for the page of the tab that opened this one, which
   * `browser.back` returns to.
   */
  entry: string | null;
  title: string;
  url: string;
  /** Its favicon's icon ID (`iconUrl`), if it has one. */
  favicon: string | null;
};

/**
 * A rectangle, in points from the page's top left; it may reach beyond the
 * page.
 */
export type HoverRegion = { x: number; y: number; width: number; height: number };

/**
 * Where the pointer counts for one of them, in points from the page's top
 * left, as the page gives it.
 */
export type HoverRegions = {
  /** Where it brings it out. */
  reveal: Array<HoverRegion>;
  /** Where it keeps it out, once it is. */
  keep: Array<HoverRegion>;
  /**
   * Whether it comes out while a button is held, as the sidebar does for a
   * tab dragged to it.
   */
  revealWhilePressed: boolean;
  /**
   * Whether it is out for something other than the pointer, as a sidebar
   * docked, or held out by what it opened, is.
   */
  out: boolean;
};

/** The primary colour, as HSB in Display P3, each part 0–1. */
export type Hsb = { hue: number; saturation: number; brightness: number };

/**
 * What a menu is for: an item, a tab of the list named by the tab that was
 * pressed.
 */
export type ItemMenuOf = {
  item: ItemRef;
  /** Which page of a kept tab was pressed, of a split's two. */
  side: number;
  /**
   * If the item is one of several rows marked together, each of them, in
   * the sidebar's order: all tabs of the list, or all pinned tabs. The menu
   * is for them all.
   */
  marked: Array<ItemRef>;
};

/**
 * An item, as the page names it: a tab of the list, which stands for its
 * split if it is in one; a group, by its ID, which Chromium keeps as the
 * group moves, to another Browser too; or a pin.
 */
export type ItemRef = { tab: number } | { group: string } | { pin: number };

/**
 * A key and the modifiers held with it, as Wren Runtime's shortcut list
 * names them (WrenKeyboard.h): `key` is one character, a letter in lower
 * case, or a key's name, such as "ArrowUp" or "F5", and `primary` is ⌘ on
 * the Mac and Ctrl elsewhere. The page writes them the same way.
 */
export type Keys = {
  key: string;
  primary?: boolean;
  shift?: boolean;
  alt?: boolean;
  /** The Mac's ⌃, which `primary` is elsewhere. */
  control?: boolean;
};

export type Landing = { kind: "this" } | { kind: "existing"; id: string } | { kind: "new"; name: string };

/**
 * How a browser window is laid out: with its tabs in the sidebar, or as a
 * stack, with their icons in a narrow strip.
 */
export type LayoutMode = "vertical" | "stack";

/**
 * Where a link from another app opens: in a Mini Wren of its own, or in a
 * new tab of the window the user browses in.
 */
export type LinksFromApps = "miniWren" | "tab";

/**
 * Where Windows' layered Snap Layouts maximise overlay goes, in the client
 * area's logical DIPs.
 */
export type MaximizeButtonRect = { x: number; y: number; width: number; height: number };

/** What a card asks of a tab's media. */
export type MediaAction = "play" | "pause" | "stop" | "previousTrack" | "nextTrack";

/**
 * Where a tab's media is as this is sent, in milliseconds. It moves on by
 * `rate` times the time since.
 */
export type MediaPosition = {
  at: number;
  duration: number;
  rate: number;
  /** It may be sought (`media.seek`). */
  seekable: boolean;
};

/** What was chosen from an item's menu, once the app has done it. */
export type MenuChoice = {
  /**
   * Its ID; null for nothing. "rename" and "delete-folder" are the page's
   * to do.
   */
  chosen: string | null;
  /** For "new-folder", the folder made, for the page to name. */
  folder: number | null;
};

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

/**
 * What a move makes again in another profile, tabs of the list or a Mini
 * Wren's page, as the page asks about it.
 */
export type MoveQuestion = {
  /** The space they go to; none for a window on a profile. */
  space: number | null;
  /** The profile they go to. */
  profile: string;
  /** What goes, for the page to name it. */
  what: MoveSubject;
  /** How many tabs go, a split's two counted. */
  tabs: number;
};

/** What a move makes again in another profile. */
export type MoveSubject = "tab" | "group" | "tabs";

/**
 * An item a move names: as the page knows it, or, dropped from another
 * window's sidebar, by the token its drag carried.
 */
export type MovingRef = { carried: string } | ItemRef;

/** What a space is made with. */
export type NewSpace = {
  name: string;
  /** `lucide:` and an icon's name, or an emoji. */
  icon: string;
  theme: SpaceTheme;
};

/** What the user chose in onboarding, which the app takes as they finish. */
export type OnboardingChoices = {
  /**
   * Their first space's icon and theme; neither if they did not choose
   * them, as when their spaces come over from another browser.
   */
  space: FirstSpace;
  /**
   * Whether ads and trackers are blocked, as they are unless the user
   * says not: in every profile there is, and in each made after.
   */
  adBlock: boolean;
  /**
   * Whether Wren saves and fills in passwords in every profile, as it
   * does unless the user says not: the Password Manager setting.
   */
  passwordManager: boolean;
};

/**
 * Where a page of a tab's history opens: in the tab, or in a copy of it
 * after it, shown or behind the active tab.
 */
export type OpenIn = "current" | "new-tab" | "background-tab";

/** What has some keys now, as the page hears it. */
export type Owner = { kind: "command"; id: string } | { kind: "wren" } | { kind: "nobody" };

/**
 * A peek, drawn in front of `behind`, the tab that opened it, until it is
 * closed, expanded or split.
 */
export type Peek = {
  tab: number;
  behind: number;
  /**
   * Where the pointer was over the window's page as it came, in points from
   * its top left, which it grows out of; null if it was beyond the page.
   */
  from: [number, number] | null;
};

/**
 * A tab, a split or a folder the user keeps: a favourite, or one of a space's
 * pins.
 */
export type Pin =
  | {
      kind: "tab";
      id: number;
      name: string | null;
      page: PinPage;
      /** When it was last used, in milliseconds since the epoch. */
      lastActive: number;
    }
  | {
      kind: "split";
      id: number;
      name: string | null;
      pages: [PinPage, PinPage];
      layout: PinLayout;
      /** The first page's share, between 0 and 1. */
      ratio: number;
      lastActive: number;
    }
  | { kind: "folder"; id: number; name: string; open: boolean; items: Array<Pin> };

export type PinLayout = "sideBySide" | "stacked";

/**
 * A pin open in the Browser: its tab, or a split pin's two, and whether
 * each is away from the pin's page.
 */
export type PinLink = { pin: number; tabs: Array<number>; away: Array<boolean> };

/** A page a pin opens on, as it was when last seen. */
export type PinPage = {
  url: string;
  title: string;
  /** Its favicon's icon ID (`iconUrl`), if it has one. */
  favicon: string | null;
};

/**
 * A pin's last use, which changes as its tabs are
 * switched to and from, more often than anything else of it.
 */
export type PinUsed = {
  pin: number;
  /** In milliseconds since the epoch, as a pin's `last_active` is. */
  lastActive: number;
};

/** What a space shows: its profile's favourites, and its own pins. */
export type Pins = { favorites: Array<Pin>; pinned: Array<Pin> };

/** A source's profile the user chose, and where it lands. */
export type PlanProfile = { id: string; landing: Landing };

/**
 * Who gets a command's key when a site uses it too: the site, which may
 * keep it from Wren, or Wren, which keeps it from the site.
 */
export type Preference = "site" | "wren";

/** A profile Chromium lists. */
export type ProfileEntry = {
  id: string;
  name: string;
  /** Its avatar's colour: #rrggbb. */
  color: string;
};

/**
 * The warning before Wren quits: whether this platform has one, whether it is
 * on, and whether policy sets it.
 */
export type QuitWarning = { supported: boolean; on: boolean; managed: boolean };

/** What became of the keys asked for a command, as the page hears it. */
export type Recorded = { kind: "set" } | { kind: "used"; by: string } | { kind: "reserved" };

/** Every setting, as the page has them. */
export type Settings = {
  archiveAfter: ArchiveAfter;
  /**
   * The user closed the box that shows where favourites go while there
   * are none.
   */
  favoritesTipDismissed: boolean;
  /**
   * How many favourites the sidebar puts in a row
   * (components/sidebar/favorites.tsx).
   */
  favoritesPerRow: FavoritesPerRow;
  /**
   * The user closed the card under the Library's list that offers to
   * make Wren the default browser.
   */
  defaultBrowserCardDismissed: boolean;
  /**
   * New versions of Wren download by themselves, to install as it
   * restarts or quits.
   */
  automaticUpdates: boolean;
  /** Wren takes beta versions too. On by default in a Beta build. */
  betaUpdates: boolean;
  /** The installed build's channel, independent of the updates the user wants. */
  channel: Channel;
  /**
   * Wren sends which of its features are used, and its crashes
   * (analytics/).
   */
  shareUsageData: boolean;
  /**
   * The ad blocker starts on in a profile made from now on; each
   * profile's is the user's to turn on or off after
   * (extensions/ad_block.rs).
   */
  blockAdsInNewProfiles: boolean;
  /**
   * Chromium's password manager is on in every profile; off, it saves,
   * fills and suggests no password (profiles/filling.rs).
   */
  passwordManager: boolean;
  /**
   * Chromium's autofill is on in every profile; off, it saves, fills and
   * suggests no address, payment method or value typed before
   * (profiles/filling.rs).
   */
  autofill: boolean;
  /**
   * How a browser window is laid out. In a stack, it has no sidebar, and
   * has a top bar (pages/ui/browser-window.tsx).
   */
  layoutMode: LayoutMode;
  /**
   * A gap is left round the page, between it and the window's edges; off,
   * the page fills the window (pages/ui/view-area.tsx).
   */
  windowMargins: boolean;
  /**
   * The window's top bar hides until its top edge is pointed at, and its
   * buttons but the window's own are in the sidebar (state/window-buttons.ts).
   * Settings shows it only where the window has that bar: in a stack, and
   * on Windows.
   */
  autoHideTopBar: boolean;
  /**
   * How much rounder, in CSS pixels, the window's corners are than Wren
   * expects on this platform, or less round below 0. The page's corners
   * follow it (state/window-corner.ts).
   */
  windowRadiusOffset: number;
  /**
   * Where the page's address shows: atop the sidebar, or atop the page,
   * in its card (components/tab-view/tab-slot.tsx). In a stack it is always
   * atop the page (state/address-bar.ts).
   */
  addressBar: AddressBar;
  /**
   * The address bar atop the page takes the colour along the page's top
   * (tabs/top_colour.rs); off, it has the space's light or dark look.
   */
  matchPageColour: boolean;
  /**
   * Wren asks before tabs go to another profile's space, where they are
   * made again without their history (sidebar/items/crossing.rs).
   */
  askBeforeProfileMove: boolean;
  /**
   * A video being watched plays in Picture in Picture while its page is out
   * of sight (tabs/auto_pip.rs).
   */
  autoPictureInPicture: boolean;
  /** Where a link from another app opens (windows/open_urls.rs). */
  linksFromApps: LinksFromApps;
};

/** What a change sets; each it leaves out stays as it is. */
export type SettingsChange = {
  archiveAfter?: ArchiveAfter;
  favoritesTipDismissed?: boolean;
  favoritesPerRow?: FavoritesPerRow;
  defaultBrowserCardDismissed?: boolean;
  automaticUpdates?: boolean;
  betaUpdates?: boolean;
  shareUsageData?: boolean;
  blockAdsInNewProfiles?: boolean;
  passwordManager?: boolean;
  autofill?: boolean;
  layoutMode?: LayoutMode;
  windowMargins?: boolean;
  autoHideTopBar?: boolean;
  windowRadiusOffset?: number;
  addressBar?: AddressBar;
  matchPageColour?: boolean;
  askBeforeProfileMove?: boolean;
  autoPictureInPicture?: boolean;
  linksFromApps?: LinksFromApps;
};

/** Pages the Settings window can open in a browser tab. */
export type SettingsLink =
  | "chromium"
  | "extensions"
  | "chromeWebStore"
  | "releaseNotes"
  | "reportProblem"
  | "repository"
  | "uBlockOrigin"
  | "kagiBangs"
  | "sparkle"
  | "velopack"
  | "henrikRuscon"
  | "radianBrowser";

/** A command, by its ID, as it is now. */
export type Shortcut = {
  id: string;
  /** Its key, or none. */
  keys: Keys | null;
  preference: Preference;
  defaultPreference: Preference;
  /** Its key or its preference differs from its default. */
  changed: boolean;
  /**
   * Why Wren always gets its key, so that it has no preference to choose;
   * null if it has one.
   */
  fixed: Fixed | null;
};

/** The sidebar as the user left it, for the next run. */
export type SidebarState = {
  /** Docked beside the page, rather than away. */
  open: boolean;
  /** The docked sidebar's width, in points. */
  width: number;
};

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

/** What a change gives a space; each it leaves out stays as it is. */
export type SpaceChange = { name?: string; icon?: string; theme?: SpaceTheme };

/** How many spaces a source keeps, and their pins. */
export type SpaceCount = {
  spaces: number;
  /** Pins, the favourites and those in folders too. */
  pins: number;
};

/** A space as it is kept, and as the page has it. */
export type SpaceEntry = {
  id: number;
  /** The profile it belongs to. */
  profile: string;
  name: string;
  icon: string;
  theme: SpaceTheme;
};

/**
 * The items of a space's menu, the same for every space.
 * What the user chose from a space's menu, each the page's to do.
 */
export type SpaceMenuChoice = "changeIcon" | "rename" | "editTheme" | "manage" | "delete";

/** How a space is coloured. Missing fields take their defaults, so a later field needs no migration. */
export type SpaceTheme = {
  /** The space's other colours are derived from it. */
  primary: Hsb;
  /** 1–3. */
  colors: number;
  wheel: ThemeWheel;
  appearance: ThemeAppearance;
  /** 0–1. */
  intensity: number;
  /** 0–1, in steps of 0.05. */
  noise: number;
  texture: ThemeTexture;
};

/**
 * The side of another tab a tab is dropped on: a half of its row, or an
 * edge of its page, which a split can stack it above or below.
 */
export type SplitSide = "left" | "right" | "top" | "bottom";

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

/** A tab group, as the sidebar heads its tabs. */
export type TabGroup = {
  id: string;
  /** "" for an untitled group. */
  title: string;
  color: GroupColor;
  collapsed: boolean;
  /**
   * What a drag of it to another window names it by; the app renews it as
   * each drag ends (sidebar/items/carry.rs).
   */
  carry: string | null;
};

/** Why a tab ignores input. Each is held and let go on its own. */
export type TabInputLock = "dialog";

/** What a tab plays, or has paused. */
export type TabMedia = {
  tab: number;
  /** The page's title for it, or else the page's own. */
  title: string;
  /** Empty if the page gives none. */
  artist: string;
  /** Where it comes from, such as the site. */
  source: string;
  /** The ID its artwork is served at (`artworkUrl`), if it has any. */
  artwork: string | null;
  playing: boolean;
  /** What the page lets a person do with it now. */
  actions: Array<MediaAction>;
  /** Where it is, unless that isn't known or it has no end. */
  position: MediaPosition | null;
  /** Its video is in Picture in Picture. */
  pictureInPicture: boolean;
};

/**
 * Where a tab is moved to: right before `beside`, or `after` it, in its row;
 * or `alone`, in a row of its own above that or below it.
 */
export type TabMove = { beside: number; after: boolean; alone: boolean };

/** A new picture of a tab's page. */
export type TabPreviewChanged = {
  tab: number;
  /** The ID it is served at (`previewUrl`). */
  preview: string;
};

/**
 * Where the page draws a tab, from what the tab is (tabs/roles.rs): in the
 * sidebar's list, on the row of the pin it is open for (`PinLink`), in front
 * of another tab, its favicon on that tab's row (`Peek`), or nowhere. A
 * hidden one is the placeholder, which stands in while the Browser has no
 * tabs, or a tab closing for a pin that has gone. Every tab is listed unless
 * its role says otherwise, so none is left out of the list by mistake.
 */
export type TabRole = "listed" | "pin" | "peek" | "hidden";

/** Two tabs shown side by side, or one above the other, as one. */
export type TabSplit = {
  id: string;
  /** The left or top tab's ID. */
  first: number;
  second: number;
  /** The first tab's share, between 0 and 1. */
  ratio: number;
  /** One above the other. */
  stacked: boolean;
};

/**
 * The address of the link under the pointer in a tab's page, or of the
 * link with the keyboard, which the page shows over it; null for none.
 */
export type TabStatus = { tab: number; link: string | null };

/** The colour along the top of a tab's page. */
export type TabTopColour = {
  tab: number;
  /** As "#rrggbb". */
  colour: string;
};

/**
 * Tabs of one of the window's Browsers whose fields changed, each whole, and
 * its open pins, which a tab's address changes (`PinLink.away`).
 */
export type TabsChanged = {
  /** The space they are the tabs of, as `BrowserTabs.space`. */
  space: number | null;
  tabs: Array<BrowserTab>;
  links: Array<PinLink>;
};

export type ThemeAppearance = "auto" | "light" | "dark";

export type ThemeTexture = "grain" | "sand" | "denim" | "tweed";

export type ThemeWheel = "complimentary" | "analogous";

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

/** The update as the window's page first reads it. */
export type UpdateFirst = {
  /**
   * The window opened with the app on a version just installed: it plays
   * what it shows of it, once.
   */
  sweep: boolean;
  phase: UpdatePhase;
  /** The new version, from "available" on. */
  version: string | null;
  /** "downloading": done so far, from 0 to 1, or null while it is not known. */
  progress: number | null;
  /** The version just installed, until its card is closed. */
  installed: string | null;
};

/**
 * Settings shows the running version and follows checks and background
 * downloads even when the browser window has no card to show.
 */
export type UpdateInfo = {
  current: string;
  /** Null when this build has no updater. */
  status: UpdaterState | null;
};

/** Where the update is, as the card shows it. */
export type UpdatePhase = "none" | "available" | "downloading" | "ready";

/** The update, as the card shows it. */
export type UpdateShown = {
  phase: UpdatePhase;
  /** The new version, from "available" on. */
  version: string | null;
  /** "downloading": done so far, from 0 to 1, or null while it is not known. */
  progress: number | null;
  /** The version just installed, until its card is closed. */
  installed: string | null;
};

/** What the updater is doing. */
export type UpdaterState =
  | { phase: "idle" }
  | { phase: "checking" }
  | { phase: "available"; version: string }
  | { phase: "downloading"; version: string; progress: number | null }
  | { phase: "ready"; version: string }
  | { phase: "upToDate" }
  | { phase: "failed" };

/** The running app and the framework it loaded, for About. */
export type Versions = { app: string; runtime: string; chromium: string };

/** Which way from the page a tab is on. */
export type Way = "back" | "forward";

/**
 * What makes a window a Mini Wren, for a page's popup, an extension's
 * popup window, an installed app's window, a link from another app or New
 * Mini Wren, drawn with a toolbar and no sidebar (pages/ui/mini-wren.tsx).
 * The page reads it (`appWindow.miniWren`).
 */
export type WindowMiniWren = {
  /**
   * The space it was opened from, whose colour its accents are, and
   * where what it opens goes.
   */
  space: number | null;
  /**
   * Whether its toolbar shows its page's address, which opens the
   * omnibox for it, with page info: Chrome gives a page's popup a
   * location bar, and the rest only a title.
   */
  address: boolean;
};

/**
 * The profile a window shows, rather than spaces: its ID, or its
 * off-the-record side.
 */
export type WindowProfile = { id: string; offTheRecord: boolean };

/**
 * The space a window is on, or that it is on none while the user makes one.
 * In one message, so the page never draws a window between the two.
 */
export type WindowSpace = { kind: "space"; id: number } | { kind: "newSpace" };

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

export const appWindow = {
  /**
   * Shows the window, once the page has drawn what it shows. Until then it
   * is hidden; later calls do nothing.
   */
  show: () => wren.invoke<null>("appWindow.show", {}),
  /**
   * What makes the window a Mini Wren; null for a browser window. It never
   * changes.
   */
  miniWren: () => wren.invoke<WindowMiniWren | null>("appWindow.miniWren", {}),
  /**
   * Moves a Mini Wren's page to a new tab of a window the user browses in,
   * in `space`, or with none, the space the app picks. A page of its own
   * profile does not load again; one of another is made again there, once
   * the user says it may (`profileMove`). That window comes forward, and
   * the Mini Wren closes. Fails for a window that is no Mini Wren, one on
   * the New Tab page, or a private page sent to another profile.
   */
  openAsTab: (space: number | null) => wren.invoke<null>("appWindow.openAsTab", { space }),
  /**
   * Whether the window is a Mini Wren on the New Tab page, drawn as the
   * omnibox alone, filling the window. The window has no buttons, and
   * closes as it goes out of use. False for a browser window.
   */
  newTabPage: () => wren.invoke<boolean>("appWindow.newTabPage", {}),
  onNewTabPage: (listener: (value: boolean) => void) => wren.on<boolean>("appWindow.newTabPage", listener),
  /** Closes the window, as its close button does. */
  close: () => wren.invoke<null>("appWindow.close", {}),
  /** Minimises the window. */
  minimize: () => wren.invoke<null>("appWindow.minimize", {}),
  /** Maximises the window, or restores it if already maximised. */
  maximize: () => wren.invoke<null>("appWindow.maximize", {}),
  /** Whether the window is maximised, which on macOS is zoomed. */
  maximized: () => wren.invoke<boolean>("appWindow.maximized", {}),
  onMaximized: (listener: (value: boolean) => void) => wren.on<boolean>("appWindow.maximized", listener),
  /**
   * Positions Windows' layered HTMAXBUTTON overlay for Snap Layouts, or
   * hides it for null.
   */
  setMaximizeButton: (rect: MaximizeButtonRect | null) => wren.invoke<null>("appWindow.setMaximizeButton", { rect }),
  /** Whether the pointer is over Windows' layered maximise button overlay. */
  maximizeHovered: () => wren.invoke<boolean>("appWindow.maximizeHovered", {}),
  onMaximizeHovered: (listener: (value: boolean) => void) => wren.on<boolean>("appWindow.maximizeHovered", listener),
  /**
   * Shows the native Win32 window system menu at client coordinates, in
   * logical DIPs.
   */
  showSystemMenu: (x: number, y: number) => wren.invoke<null>("appWindow.showSystemMenu", { x, y }),
  /**
   * Where the pointer brings out the top bar that hides by itself, and
   * keeps it out, as `sidebar.setHoverRegions` does for the sidebar.
   * Answers whether it is over now; `onTopBarHovered` says when that
   * changes.
   */
  setTopBarRegions: (regions: HoverRegions) => wren.invoke<boolean>("appWindow.setTopBarRegions", { regions }),
  onTopBarHovered: (listener: (value: boolean) => void) => wren.on<boolean>("appWindow.topBarHovered", listener),
  /**
   * Takes the keyboard from the tab that has it, for a field the user did
   * not press into.
   */
  takeKeyboard: () => wren.invoke<null>("appWindow.takeKeyboard", {}),
  /** Gives the keyboard back to the active tab's page. */
  giveBackKeyboard: () => wren.invoke<null>("appWindow.giveBackKeyboard", {}),
  /**
   * Whether the window is in use: main, or under a sheet or bubble of its
   * own.
   */
  active: () => wren.invoke<boolean>("appWindow.active", {}),
  onActive: (listener: (value: boolean) => void) => wren.on<boolean>("appWindow.active", listener),
  /**
   * Whether one of Chromium's dialogs over the window, such as an
   * extension's install prompt, blocks it as Chrome blocks its window.
   */
  blocked: () => wren.invoke<boolean>("appWindow.blocked", {}),
  onBlocked: (listener: (value: boolean) => void) => wren.on<boolean>("appWindow.blocked", listener),
  /**
   * Holds `lock` on the window's tabs, or lets it go. They ignore input
   * while any lock is held.
   */
  lockTabInput: (lock: TabInputLock, held: boolean) => wren.invoke<null>("appWindow.lockTabInput", { lock, held }),
  /**
   * Whether the window's space has an active tab, as the app knows it now.
   * The tabs the page was told can be behind: a window opened for links
   * shows its Browser with only its placeholder, then opens them.
   */
  hasActiveTab: () => wren.invoke<boolean>("appWindow.hasActiveTab", {}),
  /**
   * The space the window shows; null while it waits for its first Browser,
   * or shows a profile.
   */
  space: () => wren.invoke<WindowSpace | null>("appWindow.space", {}),
  onSpace: (listener: (value: WindowSpace | null) => void) => wren.on<WindowSpace | null>("appWindow.space", listener),
  /**
   * The profile the window shows, which it never switches from; null for a
   * window of spaces.
   */
  profile: () => wren.invoke<WindowProfile | null>("appWindow.profile", {}),
  onProfile: (listener: (value: WindowProfile | null) => void) =>
    wren.on<WindowProfile | null>("appWindow.profile", listener),
  /**
   * Brings a space forward: its tabs, or the space empty until one is
   * opened. Fails if the space is gone.
   */
  showSpace: (space: number) => wren.invoke<null>("appWindow.showSpace", { space }),
  /**
   * Puts the window on no space, for the user to make one. Fails for a
   * window not on a space.
   */
  startNewSpace: () => wren.invoke<null>("appWindow.startNewSpace", {}),
  /**
   * Brings the window back to the space it left to make one, or the one
   * used last if that is gone.
   */
  cancelNewSpace: () => wren.invoke<null>("appWindow.cancelNewSpace", {}),
  /**
   * The user chose a space from the main menu, for the page to bring
   * forward as a press would.
   */
  onChooseSpace: (listener: (value: number) => void) => wren.on<number>("appWindow.chooseSpace", listener),
  /** Whether the window is full screen, or going to be. */
  fullScreen: () => wren.invoke<boolean>("appWindow.fullScreen", {}),
  onFullScreen: (listener: (value: boolean) => void) => wren.on<boolean>("appWindow.fullScreen", listener),
  /**
   * Draws the window itself dark or light, as the page's colours are: the
   * blur behind the page, and the window's buttons. What AppKit draws over
   * the window (menus, sheets) stays as the system is.
   */
  setDark: (dark: boolean) => wren.invoke<null>("appWindow.setDark", { dark }),
  /**
   * Puts the close, minimise and zoom buttons with the close button's top
   * left at `at`, in points, or hides them for null. A no-op on platforms
   * without movable native window buttons.
   */
  setButtons: (at: [number, number] | null) => wren.invoke<null>("appWindow.setButtons", { at }),
  /** The colour the user chose for the system's controls, as #rrggbb. */
  accentColour: () => wren.invoke<string>("appWindow.accentColour", {}),
  /**
   * The user chose another; only a window whose part watches it hears this
   * (the Settings window's).
   */
  onAccentColour: (listener: (value: string) => void) => wren.on<string>("appWindow.accentColour", listener)
};

export const browser = {
  /** The address of the link under the pointer in a tab's page, or null. */
  status: (id: number) => wren.invoke<string | null>("browser.status", { id }),
  /**
   * Hears a tab's link under the pointer change; a tab its Browser does not
   * show has none.
   */
  onStatus: (listener: (value: TabStatus) => void) => wren.on<TabStatus>("browser.status", listener),
  /** A tab on an address, at the top. */
  open: (url: string) => wren.invoke<null>("browser.open", { url }),
  /** Puts the active tab's address on the clipboard. */
  copyLink: () => wren.invoke<null>("browser.copyLink", {}),
  activate: (id: number) => wren.invoke<null>("browser.activate", { id }),
  /**
   * The tab used last before tab `id`, of those shown as tabs, not a peek;
   * null if it is the only one.
   */
  usedBefore: (id: number) => wren.invoke<number | null>("browser.usedBefore", { id }),
  /**
   * A picture of the tab's page as the app has it now: the ID it is served
   * at (`previewUrl`), or null for none. One that may be out of date, or
   * none, is taken again, and `onPreviewChanged` says once it is.
   */
  preview: (id: number) => wren.invoke<string | null>("browser.preview", { id }),
  /** A new picture of a tab's page, taken as `preview` asked. */
  onPreviewChanged: (listener: (value: TabPreviewChanged) => void) =>
    wren.on<TabPreviewChanged>("browser.previewChanged", listener),
  /**
   * Follows the colour along the top of the tab's page, or stops;
   * `onTopColour` says it, soon after and as it changes.
   */
  followTopColour: (id: number, follow: boolean) => wren.invoke<null>("browser.followTopColour", { id, follow }),
  onTopColour: (listener: (value: TabTopColour) => void) => wren.on<TabTopColour>("browser.topColour", listener),
  close: (id: number) => wren.invoke<null>("browser.close", { id }),
  /**
   * Closes the tab and the other of its split, if it is in one: its row,
   * which closes whole or not at all.
   */
  closeRow: (id: number) => wren.invoke<null>("browser.closeRow", { id }),
  /**
   * Closes the list's tabs but the active one, or the active one when it is
   * the only one; the pins stay.
   */
  clear: () => wren.invoke<null>("browser.clear", {}),
  setMuted: (id: number, muted: boolean) => wren.invoke<null>("browser.setMuted", { id, muted }),
  /**
   * Back, forward, reload and stop act on the active tab. Back with nothing
   * to go back to closes the tab and returns to the tab that opened it.
   */
  back: () => wren.invoke<null>("browser.back", {}),
  forward: () => wren.invoke<null>("browser.forward", {}),
  /**
   * The pages back or forward from the one tab `id` is on, the nearest
   * first.
   */
  history: (id: number, way: Way) => wren.invoke<Array<HistoryPage>>("browser.history", { id, way }),
  /**
   * Goes to an entry of tab `id`'s history, or opens it as `openIn` says. A
   * Mini Wren always goes there itself.
   */
  goTo: (id: number, entry: string, openIn: OpenIn) => wren.invoke<null>("browser.goTo", { id, entry, openIn }),
  reload: () => wren.invoke<null>("browser.reload", {}),
  stop: () => wren.invoke<null>("browser.stop", {})
};

export const canvas = {
  /** The main menu asks for a step. */
  onStep: (listener: (value: CanvasStep) => void) => wren.on<CanvasStep>("canvas.step", listener),
  /**
   * How wide a tab's page is, as a share of the canvas's room, which the
   * app keeps with its row.
   */
  setWidth: (tab: number, width: number) => wren.invoke<null>("canvas.setWidth", { tab, width }),
  /** Moves a tab among the rows, its split with it. */
  move: (tab: number, to: TabMove) => wren.invoke<null>("canvas.move", { tab, to })
};

export const defaultBrowser = {
  /** Whether Wren is the default browser now. */
  get: () => wren.invoke<DefaultBrowser>("defaultBrowser.get", {}),
  /**
   * Asks the user, through macOS's own prompt, and answers once it goes
   * with what they chose. Every page hears of the change after.
   */
  set: () => wren.invoke<DefaultBrowser>("defaultBrowser.set", {}),
  /** It changed: here, in another window, or in System Settings. */
  onChanged: (listener: (value: DefaultBrowser) => void) => wren.on<DefaultBrowser>("defaultBrowser.changed", listener)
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

export const groups = {
  /** Collapses an open group, or opens a collapsed one. */
  toggle: (id: string) => wren.invoke<null>("groups.toggle", { id }),
  rename: (id: string, title: string) => wren.invoke<null>("groups.rename", { id, title })
};

export const items = {
  /**
   * Moves an item to a place, or several that are marked, all tabs of the
   * list or all pinned tabs, which land together from that place in the
   * order given. A tab of another of the window's spaces, or of another
   * window, moves to the destination's space first, or is made again there
   * if the space is of another profile, once the user says it may
   * (`profileMove`), and the window goes to that space. A private tab stays
   * in its own profile. A group moved to the pins becomes a folder of
   * pinned tabs. Fails where the item may not go: a group to the
   * favourites, a folder anywhere but the pins, or anything but a tab
   * alone, of the list or kept, onto another tab. Where one of several may
   * not go, none go.
   */
  move: (items: Array<MovingRef>, to: Destination) => wren.invoke<null>("items.move", { items, to }),
  /**
   * A drag of the sidebar's items ended, wherever it was dropped: the app
   * renews the tokens it carried.
   */
  dragEnded: (tokens: Array<string>) => wren.invoke<null>("items.dragEnded", { tokens }),
  /**
   * Puts a web or file address dropped on the sidebar at a place: a tab on
   * it in the list, shown, or an unopened pin among the pins or favourites.
   */
  add: (url: string, to: Destination) => wren.invoke<null>("items.add", { url, to }),
  /** Shows an item's context menu at a point in the page. */
  menu: (of: ItemMenuOf, x: number, y: number) => wren.invoke<MenuChoice>("items.menu", { of, x, y })
};

export const media = {
  /** What every tab of the window plays or has paused, on screen or not. */
  state: () => wren.invoke<Array<TabMedia>>("media.state", {}),
  /** What they play changed: the whole list again. */
  onState: (listener: (value: Array<TabMedia>) => void) => wren.on<Array<TabMedia>>("media.state", listener),
  /** Asks for one of the media's `actions`; `onState` says what came of it. */
  control: (tab: number, action: MediaAction) => wren.invoke<null>("media.control", { tab, action }),
  /** Seeks to `to`, in whole milliseconds from the start. */
  seek: (tab: number, to: number) => wren.invoke<null>("media.seek", { tab, to }),
  /** Shows the tab, switching to its space if it is in another. */
  show: (tab: number) => wren.invoke<null>("media.show", { tab })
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

export const onboarding = {
  /**
   * The user is done, with what they chose: the window closes, and the app
   * starts.
   */
  finish: (choices: OnboardingChoices) => wren.invoke<null>("onboarding.finish", { choices })
};

export const peeks = {
  /** Closes the peek, and shows the tab behind it again. */
  close: (tab: number) => wren.invoke<null>("peeks.close", { tab }),
  /** Makes the peek a tab of the list, at its top. */
  expand: (tab: number) => wren.invoke<null>("peeks.expand", { tab }),
  /**
   * Makes the peek and the tab behind it a split in the list, the peek on
   * the right.
   */
  split: (tab: number) => wren.invoke<null>("peeks.split", { tab }),
  /** The main menu's Open as Tab asks this peek to expand. */
  onExpandAsked: (listener: (value: number) => void) => wren.on<number>("peeks.expandAsked", listener)
};

export const pins = {
  /**
   * A space's favourites and pins; null for the favourites of the profile a
   * window on one shows.
   */
  list: (space: number | null) => wren.invoke<Pins>("pins.list", { space }),
  /** Pins changed, here or in another window: read them again. */
  onChanged: (listener: (value: null) => void) => wren.on<null>("pins.changed", listener),
  /**
   * Only a pin's last use changed, as its tab was switched to or from:
   * nothing need be read again.
   */
  onUsed: (listener: (value: PinUsed) => void) => wren.on<PinUsed>("pins.used", listener),
  /**
   * Makes a folder named "New Folder" among a space's pins, at the top or in
   * `parent`, at `index` (null: last), and answers its ID.
   */
  newFolder: (space: number, parent: number | null, index: number | null) =>
    wren.invoke<number>("pins.newFolder", { space, parent, index }),
  /**
   * Names a pin; null, or nothing but spaces, lets a tab or a split go by
   * its page's title again. A folder keeps a name.
   */
  rename: (id: number, name: string | null) => wren.invoke<null>("pins.rename", { id, name }),
  /** Opens a pin in the window's space, or selects its tab if it is open. */
  open: (id: number) => wren.invoke<null>("pins.open", { id }),
  /**
   * Takes an open pin's tab on `side`, its only one or a split's first or
   * second, back to the pin's page.
   */
  back: (id: number, side: number) => wren.invoke<null>("pins.back", { id, side }),
  /** Closes an open pin's tabs, leaving it unopened. */
  close: (id: number) => wren.invoke<null>("pins.close", { id }),
  /** Opens a folder, or closes it. */
  setOpen: (id: number, open: boolean) => wren.invoke<null>("pins.setOpen", { id, open }),
  /** Deletes a pin, and what is in it if it is a folder, closing their tabs. */
  delete: (id: number) => wren.invoke<null>("pins.delete", { id })
};

export const profileMove = {
  /** A move would make tabs again in another profile: it waits for `answer`. */
  onAsk: (listener: (value: MoveQuestion) => void) => wren.on<MoveQuestion>("profileMove.ask", listener),
  /** Answers what the page asks: true moves them, false leaves them. */
  answer: (go: boolean) => wren.invoke<null>("profileMove.answer", { go })
};

export const profiles = {
  /** The user's profiles, in Chromium's order. */
  list: () => wren.invoke<Array<ProfileEntry>>("profiles.list", {}),
  /**
   * Makes one, with no space, and answers with it once it is made. Fails
   * for a name that is empty.
   */
  create: (name: string) => wren.invoke<ProfileEntry>("profiles.create", { name }),
  /**
   * Opens a window for one: on its most recent space, or with none, on the
   * profile. Fails for one that is gone.
   */
  openWindow: (id: string) => wren.invoke<null>("profiles.openWindow", { id }),
  /**
   * Renames one, answering once Chromium has its new name. Fails for a name
   * that is empty.
   */
  rename: (id: string, name: string) => wren.invoke<null>("profiles.rename", { id, name }),
  /**
   * Deletes one, with its data and its spaces, once its windows have
   * closed. Fails for the last profile, or if a page keeps its tab open.
   */
  delete: (id: string) => wren.invoke<null>("profiles.delete", { id })
};

export const settings = {
  versions: () => wren.invoke<Versions>("settings.versions", {}),
  quitWarning: () => wren.invoke<QuitWarning>("settings.quitWarning", {}),
  setQuitWarning: (on: boolean) => wren.invoke<null>("settings.setQuitWarning", { on }),
  onQuitWarningChanged: (listener: (value: QuitWarning) => void) =>
    wren.on<QuitWarning>("settings.quitWarningChanged", listener),
  get: () => wren.invoke<Settings>("settings.get", {}),
  /** Sets what is given, and answers with every setting as it is now. */
  update: (change: SettingsChange) => wren.invoke<Settings>("settings.update", { change }),
  /** A setting changed, in this window or another. */
  onChanged: (listener: (value: Settings) => void) => wren.on<Settings>("settings.changed", listener),
  /**
   * Opens the Settings window, or brings it forward (a browser window's
   * page).
   */
  showWindow: () => wren.invoke<null>("settings.showWindow", {}),
  /** Opens a destination from the Settings window in a browser tab. */
  openLink: (link: SettingsLink) => wren.invoke<null>("settings.openLink", { link })
};

export const shortcuts = {
  /** Every command, as it is now. */
  get: () => wren.invoke<Array<Shortcut>>("shortcuts.get", {}),
  /** A command changed, in the Settings window. */
  onChanged: (listener: (value: Array<Shortcut>) => void) => wren.on<Array<Shortcut>>("shortcuts.changed", listener),
  /** Gives command `id` `keys`, or no key (the Settings window). */
  record: (id: string, keys: Keys | null) => wren.invoke<Recorded>("shortcuts.record", { id, keys }),
  /** What has `keys` now (the Settings window). */
  owner: (keys: Keys) => wren.invoke<Owner>("shortcuts.owner", { keys }),
  /**
   * Sets who gets command `id`'s key when a site uses it too (the Settings
   * window).
   */
  prefer: (id: string, preference: Preference) => wren.invoke<null>("shortcuts.prefer", { id, preference }),
  /**
   * Takes command `id` back to its default key and preference (the Settings
   * window).
   */
  restoreDefault: (id: string) => wren.invoke<null>("shortcuts.restoreDefault", { id }),
  /**
   * Says the Settings window records a key, or stopped, so that every key
   * reaches it while it does.
   */
  setRecording: (on: boolean) => wren.invoke<null>("shortcuts.setRecording", { on })
};

export const sidebar = {
  /** What was saved, or null for nothing yet. */
  state: () => wren.invoke<SidebarState | null>("sidebar.state", {}),
  /** Keeps the sidebar as the user left it. */
  save: (state: SidebarState) => wren.invoke<null>("sidebar.save", { state }),
  /**
   * Where the pointer brings the sidebar out and keeps it out, as the
   * window's size or the sidebar changes: the app watches every move,
   * beyond the window too. Answers whether it is over now; `onHovered`
   * says when that changes.
   */
  setHoverRegions: (regions: HoverRegions) => wren.invoke<boolean>("sidebar.setHoverRegions", { regions }),
  onHovered: (listener: (value: boolean) => void) => wren.on<boolean>("sidebar.hovered", listener)
};

export const spaces = {
  /** Every space, of any profile, in the user's order. */
  list: () => wren.invoke<Array<SpaceEntry>>("spaces.list", {}),
  /** Adds one after every other, and answers with it. */
  create: (profile: string, space: NewSpace) => wren.invoke<SpaceEntry>("spaces.create", { profile, space }),
  /** Changes what is given, and answers with the space as it is now. */
  update: (id: number, change: SpaceChange) => wren.invoke<SpaceEntry>("spaces.update", { id, change }),
  /** Moves one to `index` among every space; past the last puts it last. */
  move: (id: number, index: number) => wren.invoke<null>("spaces.move", { id, index }),
  /**
   * Fails for the app's last space, and when a page's "Leave site?" keeps
   * it; a profile can be left with none.
   */
  delete: (id: number) => wren.invoke<null>("spaces.delete", { id }),
  /**
   * Shows a space's context menu at a point in the page; answers with what
   * is chosen, for the page to do.
   */
  menu: (x: number, y: number) => wren.invoke<SpaceMenuChoice | null>("spaces.menu", { x, y }),
  /** The spaces changed, here or in another window: read them again. */
  onChanged: (listener: (value: null) => void) => wren.on<null>("spaces.changed", listener)
};

export const splits = {
  /** The first tab's share, as the divider is dragged and once it is let go. */
  setRatio: (id: string, ratio: number, dragging: boolean) =>
    wren.invoke<null>("splits.setRatio", { id, ratio, dragging })
};

export const tabs = {
  /**
   * The tabs of each of the window's Browsers, and none for its place in
   * front if that has no Browser and none on the way.
   */
  list: () => wren.invoke<Array<BrowserTabs>>("tabs.list", {}),
  /** Hears one Browser's tabs again, as their structure or order changes. */
  onList: (listener: (value: BrowserTabs) => void) => wren.on<BrowserTabs>("tabs.list", listener),
  /** Hears tabs whose fields changed. */
  onChanged: (listener: (value: TabsChanged) => void) => wren.on<TabsChanged>("tabs.changed", listener),
  /** Hears another tab become active. */
  onActive: (listener: (value: ActiveChanged) => void) => wren.on<ActiveChanged>("tabs.active", listener)
};

export const updates = {
  /** Where the update is, for Settings. */
  info: () => wren.invoke<UpdateInfo>("updates.info", {}),
  onInfoChanged: (listener: (value: UpdateInfo) => void) => wren.on<UpdateInfo>("updates.infoChanged", listener),
  /** Checks for one now. */
  check: () => wren.invoke<null>("updates.check", {}),
  /** Where the update is, as a window first reads it. */
  state: () => wren.invoke<UpdateFirst>("updates.state", {}),
  onChanged: (listener: (value: UpdateShown) => void) => wren.on<UpdateShown>("updates.changed", listener),
  /** Check for Updates… found an update: the card opens on it. */
  onOpen: (listener: (value: null) => void) => wren.on<null>("updates.open", listener),
  /** "available": downloads it. */
  download: () => wren.invoke<null>("updates.download", {}),
  /**
   * "ready": quits, installs it and opens the app again, keeping the
   * session. A page may hold the quit back.
   */
  restart: () => wren.invoke<null>("updates.restart", {}),
  /** Done with the version just installed: its card goes, in every window. */
  dismiss: () => wren.invoke<null>("updates.dismiss", {})
};
