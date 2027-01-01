// The WebView pages' side of the calls the main process answers and the
// messages it sends. Generated from the `contract!` of each file in
// src/main/ipc/ by scripts/generate/ipc.ts: change it there, and run
// `bun run codegen:ipc`.

import { appLink } from "./link";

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

/** How a bang opens: in the active tab, or in a new one, as a suggestion does. */
export type BangDisposition = "current" | "new-tab" | "new-row" | "background-tab";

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
  /**
   * Its page was let go to free its memory, and waits to load again until
   * the tab is selected (tabs/unload.rs).
   */
  discarded: boolean;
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

/** A download, as the page draws it. */
export type Download = {
  /** Wren's ID, a `u64`, which a JS number cannot hold. */
  id: string;
  /** The ID of the profile it is of; off the record, its original's. */
  profile: string;
  name: string;
  /**
   * The file's kind, as the platform's file manager says it: "PDF
   * document"; "" when it has none.
   */
  kind: string;
  /** Where it came from, after redirects. */
  url: string;
  status: DownloadStatus;
  paused: boolean;
  /** The bytes received so far, and the total; each 0 when not known. */
  received: number;
  total: number;
  /**
   * Chromium's estimate, of the time left, in whole seconds; null when it
   * has none.
   */
  secondsLeft: number | null;
  /**
   * When it started, and when it ended, in milliseconds since the Unix
   * epoch; `ended` is null until it has.
   */
  started: number;
  ended: number | null;
  warning: DownloadWarning;
  /** Chrome's sentence for the warning; "" without one. */
  warningText: string;
  failure: DownloadFailure;
  /** Done, but the file has since been moved or deleted. */
  fileRemoved: boolean;
  /** What may be done to it now. */
  actions: Array<DownloadAction>;
};

/** What may be done to a download, as Chrome's bubble offers it. */
export type DownloadAction =
  "pause" | "resume" | "cancel" | "open" | "showInFolder" | "openWhenDone" | "keep" | "discard" | "retry";

/** Why a download failed. */
export type DownloadFailure = "none" | "file" | "network" | "server" | "blocked" | "crash";

/**
 * The Library button's indicator: Chromium's download button, as its
 * toolbar would show it.
 */
export type DownloadIndicator = {
  /** Downloads in progress, and their progress together, 0 to 100. */
  inProgress: number;
  percent: number;
  /** The sizes of all of them are known; if not, the ring spins. */
  percentKnown: boolean;
  /** A file is being scanned; the ring spins. */
  scanning: boolean;
};

/** A download that has started in the window the user is in. */
export type DownloadStarted = {
  id: string;
  /**
   * Where the pointer was over the page as it did, in points from its top
   * left; null if it was outside the window.
   */
  at: [number, number] | null;
};

/** How far a download has come. */
export type DownloadStatus = "inProgress" | "done" | "cancelled" | "failed";

/** What Chromium warns of a download. */
export type DownloadWarning = "none" | "dangerous" | "suspicious";

/**
 * An extension's action, as the page info popover lists it and the
 * address field shows it while it is pinned or popped out.
 */
export type ExtensionAction = {
  id: string;
  name: string;
  pinned: boolean;
  /** Pinned by policy: it cannot be unpinned. */
  forcePinned: boolean;
  /**
   * Shown in the address field although not pinned, while its popup
   * opens, as Chrome pops its button out.
   */
  poppedOut: boolean;
  /**
   * The icon ID (`iconUrl`) of Chrome's 28-point button: the icon, with its
   * badge.
   */
  icon: string | null;
};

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

/** A section of the Library to open it at. */
export type LibraryReveal = { section: "spaces" } | { section: "downloads"; download: string | null };

export type LibrarySection = "profiles" | "spaces" | "boosts" | "downloads";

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

/** What the page asks suggestions for. */
export type OmniboxQuery = {
  text: string;
  /** The caret, in UTF-16 units. */
  cursor: number;
  /** The search engine keyword the field is in, if it is in one. */
  keyword: string | null;
  /** Do not complete inline: the user deleted or pasted. */
  noInline: boolean;
  /** The field has just opened, not been edited. */
  onFocus: boolean;
};

/** The omnibox to open. */
export type OmniboxShow = {
  target: OmniboxTarget;
  /** Closes it instead if that one is open. */
  toggles: boolean;
};

/**
 * What the omnibox is for: a new tab, as the New Tab command opens it, one in
 * a row of its own, as the plus of a stack's strip does, or the active tab's
 * address, as Open Command Bar does.
 */
export type OmniboxTarget = "new-tab" | "new-row" | "current";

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
 * How a suggestion opens: in the active tab, in a new one where new tabs go
 * (shown, or behind the active one), in a new one in a row of its own, for a
 * window laid out as a stack, in a new window, or by switching to the tab
 * that has its page.
 */
export type OpenDisposition = "current" | "new-tab" | "new-row" | "background-tab" | "new-window" | "switch";

/**
 * Where a page of a tab's history opens: in the tab, or in a copy of it
 * after it, shown or behind the active tab.
 */
export type OpenIn = "current" | "new-tab" | "background-tab";

/** What has some keys now, as the page hears it. */
export type Owner = { kind: "command"; id: string } | { kind: "wren" } | { kind: "nobody" };

/** An event only a window's page knows of. */
export type PageEvent = { event: "library_opened"; section: LibrarySection };

/** The icon a pedal's row has: that of what it opens or does. */
export type PedalIcon =
  | "library"
  | "downloads"
  | "spaces"
  | "settings"
  | "developer-tools"
  | "link"
  | "extensions"
  | "window"
  | "incognito"
  | "mini-wren"
  | "duplicate-tab"
  | "sidebar"
  | "full-screen"
  | "import"
  | "default-browser"
  | "updates"
  | "clear-data"
  | "history"
  | "passwords"
  | "site-settings";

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
  /**
   * It is back where it left the page behind from, as after a login, and
   * takes that page's place once it fills the tab.
   */
  returned: boolean;
};

/** What a page has been sent of its tabs since it last asked. */
export type PerfCounts = {
  /** The length of each message of tabs, in bytes of JSON. */
  bytes: Array<number>;
  /** How many batches of Chromium's changes sent the page any. */
  batches: number;
};

/** The user's answer to a request. */
export type PermissionAnswer = "allow" | "allow-once" | "block" | "dismiss";

/**
 * A page's request for permissions, which the page draws as a prompt off page
 * info in place of Chromium's.
 */
export type PermissionPrompt = {
  /**
   * The request's, which `permission.answer` names; as text, a u64 a JS
   * number cannot hold. A request made again is a new one.
   */
  id: string;
  /** Chrome's title: "example.com wants to". */
  title: string;
  permissions: Array<RequestedPermission>;
  /** "Allow this time" is offered for every one of them. */
  canAllowOnce: boolean;
  /**
   * Chromium wants it quiet: the site asked with no click, is known for
   * abusive requests, or is predicted to be blocked, or you chose quieter
   * messaging. The button shows a dot, and `showFull` asks for the full
   * prompt.
   */
  quiet: boolean;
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

/**
 * A pin's page as its tab shows it now, whose title may change many times a
 * minute.
 */
export type PinLook = {
  pin: number;
  /** Which of the pin's pages: 0, or 1 for a split's second. */
  side: number;
  page: PinPage;
};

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

/** The user's answer. */
export type QuitAnswer = "quit" | "always" | "cancel";

/** The warning before quitting, as the page shows it. */
export type QuitShown = {
  /**
   * It offers Always Quit, which turns the warning off: not when policy
   * sets it.
   */
  alwaysQuit: boolean;
};

/**
 * The warning before Wren quits: whether this platform has one, whether it is
 * on, and whether policy sets it.
 */
export type QuitWarning = { supported: boolean; on: boolean; managed: boolean };

/** What became of the keys asked for a command, as the page hears it. */
export type Recorded = { kind: "set" } | { kind: "used"; by: string } | { kind: "reserved" };

/** What a window's page says of the database. */
export type RecoveryNotice = { kind: "temporary" } | { kind: "restored"; taken: number };

/** One permission asked for. */
export type RequestedPermission = {
  /** Chromium's name for it: "geolocation", "media-stream-camera". */
  id: string;
  /** Chrome's line for it: "Know your location". */
  label: string;
};

/**
 * What the run's script and its page tell each other, which the app only
 * carries: src/renderer/perf/run-data.ts has its types.
 */
export type RunData = unknown;

/**
 * A place on the screens, as `RequestedBounds` counts it: on macOS in points,
 * from the bottom left of the main display.
 */
export type ScreenFrame = { x: number; y: number; width: number; height: number };

/** Every setting, as the page has them. */
export type Settings = {
  archiveAfter: ArchiveAfter;
  /** Tabs left unused this long unload (tabs/unload.rs). */
  unloadAfter: UnloadAfter;
  /**
   * The user closed the box that shows where favourites go while there
   * are none.
   */
  favoritesTipDismissed: boolean;
  /**
   * How many favourites the sidebar puts in a row
   * (features/sidebar/favorites.tsx).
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
   * buttons but the window's own are in the sidebar (features/window/window-buttons.ts).
   * Settings shows it only where the window has that bar: in a stack, and
   * on Windows.
   */
  autoHideTopBar: boolean;
  /**
   * How much rounder, in CSS pixels, the window's corners are than Wren
   * expects on this platform, or less round below 0. The page's corners
   * follow it (features/window/window-corner.ts).
   */
  windowRadiusOffset: number;
  /**
   * Where the page's address shows: atop the sidebar, or atop the page,
   * in its card (features/tab-view/tab-slot.tsx). In a stack it is always
   * atop the page (features/address/address-bar.ts).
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
  /** What the tab switcher's keys do (features/tab_switcher.rs). */
  tabSwitcher: TabSwitcherMode;
  /**
   * The installed build's channel, independent of the updates the
   * user wants. It is no setting, and has no row.
   */
  channel: Channel;
};

/** What a change sets; each it leaves out stays as it is. */
export type SettingsChange = {
  archiveAfter?: ArchiveAfter;
  unloadAfter?: UnloadAfter;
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
  tabSwitcher?: TabSwitcherMode;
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

/** The Browser's side panel: which is open, if one is, and how wide. */
export type SidePanelState = {
  open: boolean;
  /** Chromium's name for it ("ReadingList", "Bookmarks", ...). */
  id: string;
  /** In Chromium's language. */
  title: string;
  /**
   * An extension's panel: its action's icon, as an icon ID
   * (`iconUrl`).
   */
  icon: string | null;
  width: number;
};

/** The sidebar as the user left it, for the next run. */
export type SidebarState = {
  /** Docked beside the page, rather than away. */
  open: boolean;
  /** The docked sidebar's width, in points. */
  width: number;
};

/** The active tab's site, as the page info popover shows it. */
export type Site = {
  /** "https://example.com", or "" for a page with no origin of its own. */
  origin: string;
  security: SiteSecurity;
  /** Chrome's summary of it: "Connection is secure". */
  summary: string;
  /** The connection has a certificate, which `site.certificate` shows. */
  hasCertificate: boolean;
  /** A change made here applies once the page reloads. */
  reloadNeeded: boolean;
  permissions: Array<SitePermission>;
};

/**
 * A permission or setting Chrome's page info lists for the site: those set
 * for it, in use, or changed here.
 */
export type SitePermission = {
  /** Chromium's name for it: "geolocation", "notifications". */
  id: string;
  /** In Chromium's language: "Location", and "Allowed" or "Using now". */
  label: string;
  state: string;
  /** Allowed, by the site's setting or by the default. */
  allowed: boolean;
  /** Set by policy or an extension: the user cannot change it. */
  managed: boolean;
};

/** How the active tab's connection stands, as Chromium judges it. */
export type SiteSecurity = "secure" | "not-secure" | "dangerous" | "internal" | "enterprise";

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

/** A suggestion as the page draws it, its text as Chromium's list has it. */
export type Suggestion = {
  /**
   * Its place in the set, which `omnibox.open` and `omnibox.delete` name. Not
   * its place in the list, as the app leaves some out.
   */
  index: number;
  kind: SuggestionKind;
  /** Return opens it; its inline completion follows the caret. */
  isDefault: boolean;
  /** `omnibox.delete` removes it from history, or a search engine's record. */
  deletable: boolean;
  /** Its page is open in a tab, which it can switch to. */
  hasTab: boolean;
  /** The description goes first: an answer to a search. */
  swap: boolean;
  /** The main line: "youtube.com", "weather paris". */
  contents: string;
  /** The second part: the page's title, "Google Search". */
  description: string;
  /** What the field shows while it is selected. */
  fill: string;
  /**
   * For the default: the text to add after the caret, selected; "" for
   * none.
   */
  inline: string;
  /**
   * The keyword Tab enters keyword mode with ("youtube.com"), and its chip's
   * name ("YouTube"); "" for none.
   */
  keyword: string;
  keywordName: string;
  /**
   * The icon ID (`iconUrl`) of its page's favicon, once Chromium has it. A
   * search has none.
   */
  icon: string | null;
  /** The icon of a pedal. */
  pedal: PedalIcon | null;
};

/**
 * What a suggestion is, as Chromium sorts them; each without a favicon draws
 * its own icon.
 */
export type SuggestionKind =
  | "search"
  | "search-history"
  | "url"
  | "history"
  | "bookmark"
  | "open-tab"
  | "calculator"
  | "clipboard"
  | "pedal"
  | "app-pedal"
  | "other";

/** Chromium's suggestions for the text the page last asked about. */
export type Suggestions = {
  /**
   * The set they are, which choosing one names, so a click as the list
   * changes opens nothing else; as text: a u64, which a JS number cannot
   * hold.
   */
  result: string;
  suggestions: Array<Suggestion>;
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
 * hidden one is the Browser's placeholder, which shows the space empty while
 * it is active, or a tab closing for a pin that has gone. Every tab is listed
 * unless its role says otherwise, so none is left out of the list by mistake.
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

/**
 * What the tab switcher's keys do. Visual shows the tabs used last, to choose
 * one as the key's modifier is let go. Classic goes straight to the next tab
 * or the one before, in the order the window lists them.
 */
export type TabSwitcherMode = "visual" | "classic";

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

/**
 * The toast showing, Chromium's or the app's own, which the page draws in
 * place of Chromium's.
 */
export type Toast = {
  /**
   * The request's, which `toast.press` and `toast.close` name; as text, a
   * u64 a JS number cannot hold. A toast shown again is a new one.
   */
  id: string;
  /**
   * Chromium's name for it ("LinkCopied", "AddedToReadingList"), or the
   * app's for one of its own ("UrlCopied", "Zoom").
   */
  name: string;
  text: string;
  /** Its button's text, if it has one. */
  button: string | null;
  /**
   * Chromium's icon, as an icon ID (`iconUrl`), for a toast the page has none of
   * its own for; null with a spinner in its place.
   */
  icon: string | null;
  /** Something is under way: a spinner in place of its icon. */
  busy: boolean;
};

/** How long a tab goes unused before it unloads, if it does by itself. */
export type UnloadAfter = "off" | "5m" | "15m" | "30m" | "45m" | "1h" | "3h" | "5h";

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

export type VisualisedBrowser = {
  id: number;
  /** Chromium's type of it. */
  kind: string;
  /**
   * What it is for in its window: a space's ID, or a profile's after `p:`,
   * or `o:` for its off-the-record side.
   */
  place: string | null;
  /** The name of its space, if it is for one. */
  spaceName: string | null;
  profile: string | null;
  offTheRecord: boolean;
  /** It is the one its window shows. */
  front: boolean;
  /** What Chromium's session keeps with it. */
  sessionTag: string;
  /** In Chromium's order. */
  tabs: Array<VisualisedTab>;
};

/** What a tab is (`Role`, tabs/roles.rs). */
export type VisualisedRole = "listed" | "placeholder" | "pin" | "peek" | "leaving";

export type VisualisedTab = {
  id: number;
  persistentId: string;
  title: string;
  url: string;
  /** It is its Browser's active tab. */
  active: boolean;
  role: VisualisedRole;
  /** The pin it is open for, and which of the pin's pages it has. */
  pin: number | null;
  pinSide: number | null;
  /** The tab it is a peek in front of. */
  behind: number | null;
  pinned: boolean;
  /** Whether its role has Chromium pin it. */
  expectsPinned: boolean;
  sessionExcluded: boolean;
  loading: boolean;
  /** Its page was let go to free its memory. */
  discarded: boolean;
  /** Its page waits to load until it is shown, discarded or not. */
  unloaded: boolean;
  crashed: boolean;
  audible: boolean;
  muted: boolean;
  devTools: boolean;
  ignoresInput: boolean;
  group: string | null;
  split: string | null;
  openedBy: number | null;
  /** In milliseconds since 1970, or 0 if it never was. */
  lastActive: number;
};

export type VisualisedWindow = {
  /** Its own among them, of any kind. */
  id: string;
  kind: VisualisedWindowKind;
  /** It is the key window of the app in front. */
  active: boolean;
  /** It waits for its Browsers to close. */
  closing: boolean;
  /** The place it shows, as its Browsers' `place` has it. */
  place: string | null;
  /** In the order of their spaces. */
  browsers: Array<VisualisedBrowser>;
};

export type VisualisedWindowKind = "tabbed" | "miniWren" | "devTools" | "missing";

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
  get: (profileId: string) => appLink.invoke<AdBlock | null>("adBlock.get", { profileId }),
  /**
   * Turns it on or off, and answers with it after. Fails while it can't be
   * changed.
   */
  set: (profileId: string, enabled: boolean) => appLink.invoke<AdBlock | null>("adBlock.set", { profileId, enabled }),
  /**
   * A profile's ad blocker changed, here, in another window, or on
   * Chromium's extensions page.
   */
  onChanged: (listener: (value: AdBlockChange) => void) => appLink.on<AdBlockChange>("adBlock.changed", listener)
};

export const analytics = {
  /**
   * Records an event only the page knows of. The app counts it with the
   * rest, and sends the counts if the user shares usage data.
   */
  record: (event: PageEvent) => appLink.invoke<null>("analytics.record", { event })
};

export const anchors = {
  /**
   * The page's marks (features/address/anchor.tsx) that one of Chromium's
   * bubbles hangs off now, so their buttons show as pressed while it is
   * open: "page-info", "extension:<id>".
   */
  showing: () => appLink.invoke<Array<string>>("anchors.showing", {}),
  onShowing: (listener: (value: Array<string>) => void) => appLink.on<Array<string>>("anchors.showing", listener)
};

export const appWindow = {
  /**
   * Shows the window, once the page has drawn what it shows. Until then it
   * is hidden; later calls do nothing.
   */
  show: () => appLink.invoke<null>("appWindow.show", {}),
  /**
   * What makes the window a Mini Wren; null for a browser window. It never
   * changes.
   */
  miniWren: () => appLink.invoke<WindowMiniWren | null>("appWindow.miniWren", {}),
  /**
   * Moves a Mini Wren's page to a new tab of a window the user browses in,
   * in `space`, or with none, the space the app picks. A page of its own
   * profile does not load again; one of another is made again there, once
   * the user says it may (`profileMove`). That window comes forward, and
   * the Mini Wren closes. Fails for a window that is no Mini Wren, one on
   * the New Tab page, or a private page sent to another profile.
   */
  openAsTab: (space: number | null) => appLink.invoke<null>("appWindow.openAsTab", { space }),
  /**
   * Whether the window is a Mini Wren on the New Tab page, drawn as the
   * omnibox alone, filling the window. The window has no buttons, and
   * closes as it goes out of use. False for a browser window.
   */
  newTabPage: () => appLink.invoke<boolean>("appWindow.newTabPage", {}),
  onNewTabPage: (listener: (value: boolean) => void) => appLink.on<boolean>("appWindow.newTabPage", listener),
  /** Closes the window, as its close button does. */
  close: () => appLink.invoke<null>("appWindow.close", {}),
  /** Minimises the window. */
  minimize: () => appLink.invoke<null>("appWindow.minimize", {}),
  /** Maximises the window, or restores it if already maximised. */
  maximize: () => appLink.invoke<null>("appWindow.maximize", {}),
  /** Whether the window is maximised, which on macOS is zoomed. */
  maximized: () => appLink.invoke<boolean>("appWindow.maximized", {}),
  onMaximized: (listener: (value: boolean) => void) => appLink.on<boolean>("appWindow.maximized", listener),
  /**
   * Positions Windows' layered HTMAXBUTTON overlay for Snap Layouts, or
   * hides it for null.
   */
  setMaximizeButton: (rect: MaximizeButtonRect | null) => appLink.invoke<null>("appWindow.setMaximizeButton", { rect }),
  /** Whether the pointer is over Windows' layered maximise button overlay. */
  maximizeHovered: () => appLink.invoke<boolean>("appWindow.maximizeHovered", {}),
  onMaximizeHovered: (listener: (value: boolean) => void) => appLink.on<boolean>("appWindow.maximizeHovered", listener),
  /**
   * Shows the native Win32 window system menu at client coordinates, in
   * logical DIPs.
   */
  showSystemMenu: (x: number, y: number) => appLink.invoke<null>("appWindow.showSystemMenu", { x, y }),
  /**
   * Where the pointer brings out the top bar that hides by itself, and
   * keeps it out, as `sidebar.setHoverRegions` does for the sidebar.
   * Answers whether it is over now; `onTopBarHovered` says when that
   * changes.
   */
  setTopBarRegions: (regions: HoverRegions) => appLink.invoke<boolean>("appWindow.setTopBarRegions", { regions }),
  onTopBarHovered: (listener: (value: boolean) => void) => appLink.on<boolean>("appWindow.topBarHovered", listener),
  /**
   * Takes the keyboard from the tab that has it, for a field the user did
   * not press into.
   */
  takeKeyboard: () => appLink.invoke<null>("appWindow.takeKeyboard", {}),
  /** Gives the keyboard back to the active tab's page. */
  giveBackKeyboard: () => appLink.invoke<null>("appWindow.giveBackKeyboard", {}),
  /**
   * Whether the window is in use: main, or under a sheet or bubble of its
   * own.
   */
  active: () => appLink.invoke<boolean>("appWindow.active", {}),
  onActive: (listener: (value: boolean) => void) => appLink.on<boolean>("appWindow.active", listener),
  /**
   * Whether one of Chromium's dialogs over the window, such as an
   * extension's install prompt, blocks it as Chrome blocks its window.
   */
  blocked: () => appLink.invoke<boolean>("appWindow.blocked", {}),
  onBlocked: (listener: (value: boolean) => void) => appLink.on<boolean>("appWindow.blocked", listener),
  /**
   * Holds `lock` on the window's tabs, or lets it go. They ignore input
   * while any lock is held.
   */
  lockTabInput: (lock: TabInputLock, held: boolean) => appLink.invoke<null>("appWindow.lockTabInput", { lock, held }),
  /**
   * Whether the window's space has an active tab, as the app knows it now.
   * The tabs the page was told can be behind: a window opened for links
   * shows its Browser with only its placeholder, then opens them.
   */
  hasActiveTab: () => appLink.invoke<boolean>("appWindow.hasActiveTab", {}),
  /**
   * The space the window shows; null while it waits for its first Browser,
   * or shows a profile.
   */
  space: () => appLink.invoke<WindowSpace | null>("appWindow.space", {}),
  onSpace: (listener: (value: WindowSpace | null) => void) =>
    appLink.on<WindowSpace | null>("appWindow.space", listener),
  /**
   * The profile the window shows, which it never switches from; null for a
   * window of spaces.
   */
  profile: () => appLink.invoke<WindowProfile | null>("appWindow.profile", {}),
  onProfile: (listener: (value: WindowProfile | null) => void) =>
    appLink.on<WindowProfile | null>("appWindow.profile", listener),
  /**
   * Brings a space forward: its tabs, or the space empty until one is
   * opened. Fails if the space is gone.
   */
  showSpace: (space: number) => appLink.invoke<null>("appWindow.showSpace", { space }),
  /**
   * Puts the window on no space, for the user to make one. Fails for a
   * window not on a space.
   */
  startNewSpace: () => appLink.invoke<null>("appWindow.startNewSpace", {}),
  /**
   * Brings the window back to the space it left to make one, or the one
   * used last if that is gone.
   */
  cancelNewSpace: () => appLink.invoke<null>("appWindow.cancelNewSpace", {}),
  /**
   * The user chose a space from the main menu, for the page to bring
   * forward as a press would.
   */
  onChooseSpace: (listener: (value: number) => void) => appLink.on<number>("appWindow.chooseSpace", listener),
  /** Whether the window is full screen, or going to be. */
  fullScreen: () => appLink.invoke<boolean>("appWindow.fullScreen", {}),
  onFullScreen: (listener: (value: boolean) => void) => appLink.on<boolean>("appWindow.fullScreen", listener),
  /**
   * Draws the window itself dark or light, as the page's colours are: the
   * blur behind the page, and the window's buttons. What AppKit draws over
   * the window (menus, sheets) stays as the system is.
   */
  setDark: (dark: boolean) => appLink.invoke<null>("appWindow.setDark", { dark }),
  /**
   * Whether the system draws a backdrop behind the page, such as macOS's
   * blur or Windows 11's Mica. Without one, the page draws its own
   * background. It never changes.
   */
  hasBackdrop: () => appLink.invoke<boolean>("appWindow.hasBackdrop", {}),
  /**
   * Puts the close, minimise and zoom buttons with the close button's top
   * left at `at`, in points, or hides them for null. A no-op on platforms
   * without movable native window buttons.
   */
  setButtons: (at: [number, number] | null) => appLink.invoke<null>("appWindow.setButtons", { at }),
  /** The colour the user chose for the system's controls, as #rrggbb. */
  accentColour: () => appLink.invoke<string>("appWindow.accentColour", {}),
  /**
   * The user chose another; only a window whose part watches it hears this
   * (the Settings window's).
   */
  onAccentColour: (listener: (value: string) => void) => appLink.on<string>("appWindow.accentColour", listener)
};

export const browser = {
  /** The address of the link under the pointer in a tab's page, or null. */
  status: (id: number) => appLink.invoke<string | null>("browser.status", { id }),
  /**
   * Hears a tab's link under the pointer change; a tab its Browser does not
   * show has none.
   */
  onStatus: (listener: (value: TabStatus) => void) => appLink.on<TabStatus>("browser.status", listener),
  /** A tab on an address, at the top. */
  open: (url: string) => appLink.invoke<null>("browser.open", { url }),
  /** Puts the active tab's address on the clipboard. */
  copyLink: () => appLink.invoke<null>("browser.copyLink", {}),
  activate: (id: number) => appLink.invoke<null>("browser.activate", { id }),
  /**
   * The tab used last before tab `id`, of those shown as tabs, not a peek;
   * null if it is the only one.
   */
  usedBefore: (id: number) => appLink.invoke<number | null>("browser.usedBefore", { id }),
  /**
   * A picture of the tab's page as the app has it now: the ID it is served
   * at (`previewUrl`), or null for none. One that may be out of date, or
   * none, is taken again, and `onPreviewChanged` says once it is.
   */
  preview: (id: number) => appLink.invoke<string | null>("browser.preview", { id }),
  /** A new picture of a tab's page, taken as `preview` asked. */
  onPreviewChanged: (listener: (value: TabPreviewChanged) => void) =>
    appLink.on<TabPreviewChanged>("browser.previewChanged", listener),
  /**
   * Follows the colour along the top of the tab's page, or stops;
   * `onTopColour` says it, soon after and as it changes.
   */
  followTopColour: (id: number, follow: boolean) => appLink.invoke<null>("browser.followTopColour", { id, follow }),
  onTopColour: (listener: (value: TabTopColour) => void) => appLink.on<TabTopColour>("browser.topColour", listener),
  close: (id: number) => appLink.invoke<null>("browser.close", { id }),
  /**
   * Closes the tab and the other of its split, if it is in one: its row,
   * which closes whole or not at all.
   */
  closeRow: (id: number) => appLink.invoke<null>("browser.closeRow", { id }),
  /**
   * Closes the list's tabs but the active one, or the active one when it is
   * the only one; the pins stay.
   */
  clear: () => appLink.invoke<null>("browser.clear", {}),
  setMuted: (id: number, muted: boolean) => appLink.invoke<null>("browser.setMuted", { id, muted }),
  /**
   * Back, forward, reload and stop act on the active tab. Back with nothing
   * to go back to closes the tab and returns to the tab that opened it.
   */
  back: () => appLink.invoke<null>("browser.back", {}),
  forward: () => appLink.invoke<null>("browser.forward", {}),
  /**
   * The pages back or forward from the one tab `id` is on, the nearest
   * first.
   */
  history: (id: number, way: Way) => appLink.invoke<Array<HistoryPage>>("browser.history", { id, way }),
  /**
   * Goes to an entry of tab `id`'s history, or opens it as `openIn` says. A
   * Mini Wren always goes there itself.
   */
  goTo: (id: number, entry: string, openIn: OpenIn) => appLink.invoke<null>("browser.goTo", { id, entry, openIn }),
  reload: () => appLink.invoke<null>("browser.reload", {}),
  stop: () => appLink.invoke<null>("browser.stop", {})
};

export const canvas = {
  /** The main menu asks for a step. */
  onStep: (listener: (value: CanvasStep) => void) => appLink.on<CanvasStep>("canvas.step", listener),
  /**
   * How wide a tab's page is, as a share of the canvas's room, which the
   * app keeps with its row.
   */
  setWidth: (tab: number, width: number) => appLink.invoke<null>("canvas.setWidth", { tab, width }),
  /** Moves a tab among the rows, its split with it. */
  move: (tab: number, to: TabMove) => appLink.invoke<null>("canvas.move", { tab, to })
};

export const defaultBrowser = {
  /** Whether Wren is the default browser now. */
  get: () => appLink.invoke<DefaultBrowser>("defaultBrowser.get", {}),
  /**
   * Asks the user, through macOS's own prompt, and answers once it goes
   * with what they chose. Every page hears of the change after.
   */
  set: () => appLink.invoke<DefaultBrowser>("defaultBrowser.set", {}),
  /** It changed: here, in another window, or in System Settings. */
  onChanged: (listener: (value: DefaultBrowser) => void) =>
    appLink.on<DefaultBrowser>("defaultBrowser.changed", listener)
};

export const downloads = {
  /**
   * The downloads the shelf lists, Chrome's bubble's (the last 24 hours, at
   * most 30): on the record every open profile's, off it its own; each
   * profile's in progress first, then paused, then the rest, newest first.
   */
  list: () => appLink.invoke<Array<Download>>("downloads.list", {}),
  onList: (listener: (value: Array<Download>) => void) => appLink.on<Array<Download>>("downloads.list", listener),
  /**
   * The downloads the Library lists: the same profiles' whole history, as
   * chrome://downloads has it, each profile's newest first.
   */
  history: () => appLink.invoke<Array<Download>>("downloads.history", {}),
  onHistory: (listener: (value: Array<Download>) => void) => appLink.on<Array<Download>>("downloads.history", listener),
  /**
   * Hears downloads of the history whose progress or state changed, each
   * whole, while the history's list stays as it was.
   */
  onHistoryChanged: (listener: (value: Array<Download>) => void) =>
    appLink.on<Array<Download>>("downloads.historyChanged", listener),
  /**
   * Looks whether the files of finished downloads are still there. Those
   * moved or deleted come as changes to the lists.
   */
  checkFiles: () => appLink.invoke<null>("downloads.checkFiles", {}),
  /** Null while no download runs. */
  indicator: () => appLink.invoke<DownloadIndicator | null>("downloads.indicator", {}),
  onIndicator: (listener: (value: DownloadIndicator | null) => void) =>
    appLink.on<DownloadIndicator | null>("downloads.indicator", listener),
  /**
   * Each download that starts in the window the user is in, after the list
   * that has it.
   */
  onStarted: (listener: (value: DownloadStarted) => void) => appLink.on<DownloadStarted>("downloads.started", listener),
  /**
   * The ID its thumbnail is served by (`iconUrl`): its file's once done,
   * else its type's icon; null for none. The page asks again as the
   * download ends.
   */
  thumbnail: (id: string) => appLink.invoke<string | null>("downloads.thumbnail", { id }),
  /** One of the download's `actions`. */
  perform: (id: string, action: DownloadAction) => appLink.invoke<null>("downloads.perform", { id, action }),
  /**
   * Drags the download's file out of the page, to any app that takes files,
   * while the pointer is pressed; answers once the drag is over.
   */
  drag: (id: string) => appLink.invoke<null>("downloads.drag", { id }),
  /**
   * Shows the download's context menu at a point in the page; the app does
   * what is chosen, then answers with its ID.
   */
  menu: (id: string, x: number, y: number) => appLink.invoke<string | null>("downloads.menu", { id, x, y }),
  /**
   * All downloads are done, and the shelf shows them for a few seconds, as
   * Chrome's bubble does; answer `shelfDone` as it goes.
   */
  onShowShelf: (listener: (value: null) => void) => appLink.on<null>("downloads.showShelf", listener),
  /** The shelf `onShowShelf` showed has gone. */
  shelfDone: () => appLink.invoke<null>("downloads.shelfDone", {})
};

export const extensions = {
  /** The Browser's extensions with an action, in their order. */
  actions: () => appLink.invoke<Array<ExtensionAction>>("extensions.actions", {}),
  onActions: (listener: (value: Array<ExtensionAction>) => void) =>
    appLink.on<Array<ExtensionAction>>("extensions.actions", listener),
  /** As a click on its button: its popup opens below its anchor. */
  click: (id: string) => appLink.invoke<null>("extensions.click", { id }),
  /** Pins it to the address field, or unpins it; `onActions` says so. */
  setPinned: (id: string, pinned: boolean) => appLink.invoke<null>("extensions.setPinned", { id, pinned }),
  /**
   * Chromium's menu for it (pin, options, site access, remove), at its
   * anchor.
   */
  menu: (id: string) => appLink.invoke<null>("extensions.menu", { id })
};

export const find = {
  /**
   * The find open in the active tab, or null while none is. Chromium
   * decides when one opens, and when it ends.
   */
  state: () => appLink.invoke<FindBar | null>("find.state", {}),
  /** The find opened, ended, or changed: its string, or its matches. */
  onState: (listener: (value: FindBar | null) => void) => appLink.on<FindBar | null>("find.state", listener),
  /**
   * A find opened (⌘F, Find Next), or was asked for again while open.
   * Heard before `onState` has the bar.
   */
  onShow: (listener: (value: FindShown) => void) => appLink.on<FindShown>("find.show", listener),
  /**
   * As typing in Chrome's bar: its matches are counted and highlighted, and
   * the first after the current one becomes current. "" clears them.
   */
  set: (text: string) => appLink.invoke<null>("find.set", { text }),
  /** To the next match or the previous one, wrapping at the ends. */
  step: (backwards: boolean) => appLink.invoke<null>("find.step", { backwards }),
  /**
   * Ends the find, the current match left selected, and gives the active
   * tab's page the keyboard back. `activate` clicks the match, a link, as
   * Control-Return does.
   */
  end: (activate: boolean) => appLink.invoke<null>("find.end", { activate })
};

export const groups = {
  /** Collapses an open group, or opens a collapsed one. */
  toggle: (id: string) => appLink.invoke<null>("groups.toggle", { id }),
  rename: (id: string, title: string) => appLink.invoke<null>("groups.rename", { id, title })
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
  move: (items: Array<MovingRef>, to: Destination) => appLink.invoke<null>("items.move", { items, to }),
  /**
   * A drag of the sidebar's items ended, wherever it was dropped: the app
   * renews the tokens it carried.
   */
  dragEnded: (tokens: Array<string>) => appLink.invoke<null>("items.dragEnded", { tokens }),
  /**
   * Puts a web or file address dropped on the sidebar at a place: a tab on
   * it in the list, shown, or an unopened pin among the pins or favourites.
   */
  add: (url: string, to: Destination) => appLink.invoke<null>("items.add", { url, to }),
  /** Shows an item's context menu at a point in the page. */
  menu: (of: ItemMenuOf, x: number, y: number) => appLink.invoke<MenuChoice>("items.menu", { of, x, y })
};

export const library = {
  /**
   * Opens the Library at a section, or at the one it last showed if none is
   * named.
   */
  onReveal: (listener: (value: LibraryReveal | null) => void) =>
    appLink.on<LibraryReveal | null>("library.reveal", listener)
};

export const media = {
  /** What every tab of the window plays or has paused, on screen or not. */
  state: () => appLink.invoke<Array<TabMedia>>("media.state", {}),
  /** What they play changed: the whole list again. */
  onState: (listener: (value: Array<TabMedia>) => void) => appLink.on<Array<TabMedia>>("media.state", listener),
  /** Asks for one of the media's `actions`; `onState` says what came of it. */
  control: (tab: number, action: MediaAction) => appLink.invoke<null>("media.control", { tab, action }),
  /** Seeks to `to`, in whole milliseconds from the start. */
  seek: (tab: number, to: number) => appLink.invoke<null>("media.seek", { tab, to }),
  /** Shows the tab, switching to its space if it is in another. */
  show: (tab: number) => appLink.invoke<null>("media.show", { tab })
};

export const menu = {
  /**
   * The main menu's Toggle Sidebar (⌘S), which has the key while a tab has
   * the keyboard too.
   */
  onToggleSidebar: (listener: (value: null) => void) => appLink.on<null>("menu.toggleSidebar", listener),
  /**
   * The main menu, as a popup at a point in the page, where there is no
   * menu bar. Answers once it closes.
   */
  showMainMenu: (x: number, y: number) => appLink.invoke<null>("menu.showMainMenu", { x, y })
};

export const migrate = {
  /** Where the page is. */
  context: () => appLink.invoke<MigrateContext>("migrate.context", {}),
  /**
   * The browsers installed that have a real profile, or whose profiles
   * macOS keeps from Wren, by name.
   */
  sources: () => appLink.invoke<Array<MigrateSource>>("migrate.sources", {}),
  /** What one of a source's profiles has. */
  survey: (source: string, profile: string) => appLink.invoke<Survey>("migrate.survey", { source, profile }),
  /** Starts bringing it over; it fails while another run is going. */
  start: (plan: MigratePlan) => appLink.invoke<MigrateRun>("migrate.start", { plan }),
  /** The run going or last finished, if there is one. */
  run: () => appLink.invoke<MigrateRun | null>("migrate.run", {}),
  /** The run moved on. */
  onProgress: (listener: (value: MigrateRun) => void) => appLink.on<MigrateRun>("migrate.progress", listener),
  /**
   * Opens the system's settings where the user lets Wren read what macOS
   * keeps from it.
   */
  openAccessSettings: () => appLink.invoke<null>("migrate.openAccessSettings", {})
};

export const omnibox = {
  /**
   * The active tab's address to edit, or "" on a page with none to show (the
   * New Tab page).
   */
  location: () => appLink.invoke<string>("omnibox.location", {}),
  /**
   * Asks for suggestions, answered with those Chromium has at once (null
   * without a Browser); `onSuggestions` brings the rest.
   */
  query: (query: OmniboxQuery) => appLink.invoke<Suggestions | null>("omnibox.query", { query }),
  /**
   * More of Chromium's suggestions for the query, or an icon of one.
   * Nothing is heard once the omnibox stops.
   */
  onSuggestions: (listener: (value: Suggestions) => void) => appLink.on<Suggestions>("omnibox.suggestions", listener),
  /**
   * Opens a suggestion as Chrome does, so history and search engines learn
   * from it, and ends the query.
   */
  open: (result: string, index: number, disposition: OpenDisposition) =>
    appLink.invoke<null>("omnibox.open", { result, index, disposition }),
  /**
   * Opens a bang's address, ending the query as `open` does, unless it opens
   * behind the active tab.
   */
  navigate: (url: string, disposition: BangDisposition) =>
    appLink.invoke<null>("omnibox.navigate", { url, disposition }),
  /**
   * Removes a suggestion from history or a search engine's record, as
   * Chrome's X does; `onSuggestions` brings the list without it.
   */
  delete: (result: string, index: number) => appLink.invoke<null>("omnibox.delete", { result, index }),
  /** Ends the query, and gives the active tab's page the keyboard back. */
  close: () => appLink.invoke<null>("omnibox.close", {}),
  /**
   * Makes sure the window's space has a Browser to ask, making it one with
   * no tab yet; settled once it has.
   */
  prepare: () => appLink.invoke<null>("omnibox.prepare", {}),
  /**
   * Which omnibox the page shows, if one: ⌘W closes the one for a new tab
   * rather than a tab.
   */
  shown: (target: OmniboxTarget | null) => appLink.invoke<null>("omnibox.shown", { target }),
  /** The app closes the omnibox: ⌘W with the one for a new tab open. */
  onHide: (listener: (value: null) => void) => appLink.on<null>("omnibox.hide", listener),
  /** The omnibox for `target`, asked for from the main menu. */
  onShow: (listener: (value: OmniboxShow) => void) => appLink.on<OmniboxShow>("omnibox.show", listener)
};

export const onboarding = {
  /**
   * The user is done, with what they chose: the window closes, and the app
   * starts.
   */
  finish: (choices: OnboardingChoices) => appLink.invoke<null>("onboarding.finish", { choices })
};

export const peeks = {
  /** Closes the peek, and shows the tab behind it again. */
  close: (tab: number) => appLink.invoke<null>("peeks.close", { tab }),
  /** Makes the peek a tab of the list, at its top. */
  expand: (tab: number) => appLink.invoke<null>("peeks.expand", { tab }),
  /**
   * Makes the peek and the tab behind it a split in the list, the peek on
   * the right.
   */
  split: (tab: number) => appLink.invoke<null>("peeks.split", { tab }),
  /**
   * Gives the peek, which has returned to where it left from and now fills
   * the tab, the place of the pin's tab behind it.
   */
  takePlace: (tab: number) => appLink.invoke<null>("peeks.takePlace", { tab }),
  /** The main menu's Open as Tab asks this peek to expand. */
  onExpandAsked: (listener: (value: number) => void) => appLink.on<number>("peeks.expandAsked", listener)
};

export const perf = {
  /** The run's settings; null outside one. */
  config: () => appLink.invoke<RunData | null>("perf.config", {}),
  /** Adds a line to the run's output. */
  report: (entry: RunData) => appLink.invoke<null>("perf.report", { entry }),
  /**
   * Puts the window at `frame`. Only in a run, and the Settings window's
   * page calls it too.
   */
  place: (frame: ScreenFrame) => appLink.invoke<null>("perf.place", { frame }),
  /** Answers at once, to time the channel by. */
  ping: () => appLink.invoke<null>("perf.ping", {}),
  /**
   * What the page has been sent since the last call, which starts the
   * counts again.
   */
  counts: () => appLink.invoke<PerfCounts>("perf.counts", {}),
  /**
   * Puts tabs of the window's list in a new group, as the tab's menu does,
   * which no drag can. Only in a run.
   */
  group: (tabs: Array<number>) => appLink.invoke<null>("perf.group", { tabs }),
  /**
   * What an item's menu holds, without showing it: its items' labels, with
   * " | " for each line between them, a disabled one in brackets, and a
   * submenu's label followed by ">". Only in a run.
   */
  menu: (of: ItemMenuOf) => appLink.invoke<string>("perf.menu", { of }),
  /**
   * Does what the item of a label would, chosen from an item's menu
   * (`items.menu`). Fails for a label the menu has not, or has disabled.
   * Only in a run.
   */
  choose: (of: ItemMenuOf, label: string) => appLink.invoke<MenuChoice>("perf.choose", { of, label }),
  /**
   * Reopens what the window's space closed last, as Reopen Closed Tab does,
   * which no call of the page's does. Only in a run.
   */
  reopenClosedTab: () => appLink.invoke<null>("perf.reopenClosedTab", {}),
  /**
   * Moves the tab in front one place up (-1) or down (1), as Move Tab Up and
   * Move Tab Down do, which no call of the page's does. Only in a run.
   */
  moveTab: (by: number) => appLink.invoke<null>("perf.moveTab", { by }),
  /**
   * The addresses of the window's tabs that are closing for a pin that has
   * gone, which no sidebar draws until they have. Only in a run.
   */
  leaving: () => appLink.invoke<Array<string>>("perf.leaving", {}),
  /**
   * Tells the page the pointer is over the sidebar or the window's left
   * edge, or not, as the app does as it moves. Only in a run.
   */
  hover: (over: boolean) => appLink.invoke<null>("perf.hover", { over }),
  /**
   * Opens Chromium's find bar on the active tab, as Edit ▸ Find (⌘F) does.
   * Only in a run.
   */
  openFind: () => appLink.invoke<null>("perf.openFind", {}),
  /**
   * Opens `url` in a peek in front of tab `behind`, as Development's Open
   * Peek Tab does. Only in a run.
   */
  openPeek: (behind: number, url: string) => appLink.invoke<null>("perf.openPeek", { behind, url }),
  /**
   * Opens the tab switcher or moves it on, as ⌃Tab does with Control held.
   * Only in a run.
   */
  stepTabSwitcher: () => appLink.invoke<null>("perf.stepTabSwitcher", {}),
  /** Ends the run: the app quits. */
  done: () => appLink.invoke<null>("perf.done", {})
};

export const permission = {
  /** Null while no request is open. */
  state: () => appLink.invoke<PermissionPrompt | null>("permission.state", {}),
  onState: (listener: (value: PermissionPrompt | null) => void) =>
    appLink.on<PermissionPrompt | null>("permission.state", listener),
  /**
   * Answers the request, which closes; `onState` follows. An Allow too soon
   * after it opened fails, and it stays, as Chrome ignores such a click.
   */
  answer: (id: string, answer: PermissionAnswer) => appLink.invoke<null>("permission.answer", { id, answer }),
  /** A quiet request's full prompt, which comes as a new request. */
  showFull: (id: string) => appLink.invoke<null>("permission.showFull", { id })
};

export const pins = {
  /**
   * A space's favourites and pins; null for the favourites of the profile a
   * window on one shows.
   */
  list: (space: number | null) => appLink.invoke<Pins>("pins.list", { space }),
  /** Pins changed, here or in another window: read them again. */
  onChanged: (listener: (value: null) => void) => appLink.on<null>("pins.changed", listener),
  /**
   * Only a pin's last use changed, as its tab was switched to or from:
   * nothing need be read again.
   */
  onUsed: (listener: (value: PinUsed) => void) => appLink.on<PinUsed>("pins.used", listener),
  /**
   * Only a pin's page's title or favicon changed, as its tab's did: nothing
   * need be read again.
   */
  onLook: (listener: (value: PinLook) => void) => appLink.on<PinLook>("pins.look", listener),
  /**
   * Makes a folder named "New Folder" among a space's pins, at the top or in
   * `parent`, at `index` (null: last), and answers its ID.
   */
  newFolder: (space: number, parent: number | null, index: number | null) =>
    appLink.invoke<number>("pins.newFolder", { space, parent, index }),
  /**
   * Names a pin; null, or nothing but spaces, lets a tab or a split go by
   * its page's title again. A folder keeps a name.
   */
  rename: (id: number, name: string | null) => appLink.invoke<null>("pins.rename", { id, name }),
  /** Opens a pin in the window's space, or selects its tab if it is open. */
  open: (id: number) => appLink.invoke<null>("pins.open", { id }),
  /**
   * Takes an open pin's tab on `side`, its only one or a split's first or
   * second, back to the pin's page.
   */
  back: (id: number, side: number) => appLink.invoke<null>("pins.back", { id, side }),
  /** Closes an open pin's tabs, leaving it unopened. */
  close: (id: number) => appLink.invoke<null>("pins.close", { id }),
  /** Opens a folder, or closes it. */
  setOpen: (id: number, open: boolean) => appLink.invoke<null>("pins.setOpen", { id, open }),
  /** Deletes a pin, and what is in it if it is a folder, closing their tabs. */
  delete: (id: number) => appLink.invoke<null>("pins.delete", { id })
};

export const profileMove = {
  /** A move would make tabs again in another profile: it waits for `answer`. */
  onAsk: (listener: (value: MoveQuestion) => void) => appLink.on<MoveQuestion>("profileMove.ask", listener),
  /** Answers what the page asks: true moves them, false leaves them. */
  answer: (go: boolean) => appLink.invoke<null>("profileMove.answer", { go })
};

export const profiles = {
  /** The user's profiles, in Chromium's order. */
  list: () => appLink.invoke<Array<ProfileEntry>>("profiles.list", {}),
  /**
   * Makes one, with no space, and answers with it once it is made. Fails
   * for a name that is empty.
   */
  create: (name: string) => appLink.invoke<ProfileEntry>("profiles.create", { name }),
  /**
   * Opens a window for one: on its most recent space, or with none, on the
   * profile. Fails for one that is gone.
   */
  openWindow: (id: string) => appLink.invoke<null>("profiles.openWindow", { id }),
  /**
   * Renames one, answering once Chromium has its new name. Fails for a name
   * that is empty.
   */
  rename: (id: string, name: string) => appLink.invoke<null>("profiles.rename", { id, name }),
  /**
   * Deletes one, with its data and its spaces, once its windows have
   * closed. Fails for the last profile, or if a page keeps its tab open.
   */
  delete: (id: string) => appLink.invoke<null>("profiles.delete", { id })
};

export const quit = {
  /**
   * ⌘Q warns, in this window's page; the quit waits for its answer. ⌘Q
   * again quits without one.
   */
  onShow: (listener: (value: QuitShown) => void) => appLink.on<QuitShown>("quit.show", listener),
  /** ⌘Q again quits without the page's answer: the warning goes. */
  onHide: (listener: (value: null) => void) => appLink.on<null>("quit.hide", listener),
  /** Answers the warning this window's page shows. */
  answer: (answer: QuitAnswer) => appLink.invoke<null>("quit.answer", { answer })
};

export const recovery = {
  /** What the window says of the database, if anything. */
  notice: () => appLink.invoke<RecoveryNotice | null>("recovery.notice", {}),
  onNoticeChanged: (listener: (value: RecoveryNotice | null) => void) =>
    appLink.on<RecoveryNotice | null>("recovery.noticeChanged", listener),
  /** Read: a backup's notice goes, in every window. */
  dismiss: () => appLink.invoke<null>("recovery.dismiss", {})
};

export const settings = {
  versions: () => appLink.invoke<Versions>("settings.versions", {}),
  quitWarning: () => appLink.invoke<QuitWarning>("settings.quitWarning", {}),
  setQuitWarning: (on: boolean) => appLink.invoke<null>("settings.setQuitWarning", { on }),
  onQuitWarningChanged: (listener: (value: QuitWarning) => void) =>
    appLink.on<QuitWarning>("settings.quitWarningChanged", listener),
  get: () => appLink.invoke<Settings>("settings.get", {}),
  /** Sets what is given, and answers with every setting as it is now. */
  update: (change: SettingsChange) => appLink.invoke<Settings>("settings.update", { change }),
  /** A setting changed, in this window or another. */
  onChanged: (listener: (value: Settings) => void) => appLink.on<Settings>("settings.changed", listener),
  /**
   * Opens the Settings window, or brings it forward (a browser window's
   * page).
   */
  showWindow: () => appLink.invoke<null>("settings.showWindow", {}),
  /** Opens a destination from the Settings window in a browser tab. */
  openLink: (link: SettingsLink) => appLink.invoke<null>("settings.openLink", { link })
};

export const shortcuts = {
  /** Every command, as it is now. */
  get: () => appLink.invoke<Array<Shortcut>>("shortcuts.get", {}),
  /** A command changed, in the Settings window. */
  onChanged: (listener: (value: Array<Shortcut>) => void) => appLink.on<Array<Shortcut>>("shortcuts.changed", listener),
  /** Gives command `id` `keys`, or no key (the Settings window). */
  record: (id: string, keys: Keys | null) => appLink.invoke<Recorded>("shortcuts.record", { id, keys }),
  /** What has `keys` now (the Settings window). */
  owner: (keys: Keys) => appLink.invoke<Owner>("shortcuts.owner", { keys }),
  /**
   * Sets who gets command `id`'s key when a site uses it too (the Settings
   * window).
   */
  prefer: (id: string, preference: Preference) => appLink.invoke<null>("shortcuts.prefer", { id, preference }),
  /**
   * Takes command `id` back to its default key and preference (the Settings
   * window).
   */
  restoreDefault: (id: string) => appLink.invoke<null>("shortcuts.restoreDefault", { id }),
  /**
   * Says the Settings window records a key, or stopped, so that every key
   * reaches it while it does.
   */
  setRecording: (on: boolean) => appLink.invoke<null>("shortcuts.setRecording", { on })
};

export const sidePanel = {
  /**
   * The side panel now; `onState` says when it changes, Chromium's own
   * opening of one included.
   */
  state: () => appLink.invoke<SidePanelState>("sidePanel.state", {}),
  onState: (listener: (value: SidePanelState) => void) => appLink.on<SidePanelState>("sidePanel.state", listener),
  /** Opens a panel by Chromium's name for it. */
  show: (id: string) => appLink.invoke<null>("sidePanel.show", { id }),
  close: () => appLink.invoke<null>("sidePanel.close", {}),
  /**
   * The width the user drags the panel to, as they drag, which Chromium
   * keeps for the kind of panel.
   */
  setWidth: (width: number) => appLink.invoke<null>("sidePanel.setWidth", { width })
};

export const sidebar = {
  /** What was saved, or null for nothing yet. */
  state: () => appLink.invoke<SidebarState | null>("sidebar.state", {}),
  /** Keeps the sidebar as the user left it. */
  save: (state: SidebarState) => appLink.invoke<null>("sidebar.save", { state }),
  /**
   * Where the pointer brings the sidebar out and keeps it out, as the
   * window's size or the sidebar changes: the app watches every move,
   * beyond the window too. Answers whether it is over now; `onHovered`
   * says when that changes.
   */
  setHoverRegions: (regions: HoverRegions) => appLink.invoke<boolean>("sidebar.setHoverRegions", { regions }),
  onHovered: (listener: (value: boolean) => void) => appLink.on<boolean>("sidebar.hovered", listener)
};

export const site = {
  /** Null before the active tab has shown a page. */
  state: () => appLink.invoke<Site | null>("site.state", {}),
  onState: (listener: (value: Site | null) => void) => appLink.on<Site | null>("site.state", listener),
  /**
   * A permission's menu at a point in the page; the app sets what is
   * chosen, then answers with it.
   */
  permissionMenu: (id: string, x: number, y: number) =>
    appLink.invoke<string | null>("site.permissionMenu", { id, x, y }),
  /**
   * The site's other settings (Chromium's pages and dialogs for it), as
   * `permissionMenu`.
   */
  menu: (x: number, y: number) => appLink.invoke<string | null>("site.menu", { x, y }),
  /** Chromium's certificate viewer, for a connection with one. */
  certificate: () => appLink.invoke<null>("site.certificate", {}),
  /** Reloads the page, for the changes made to apply. */
  reload: () => appLink.invoke<null>("site.reload", {})
};

export const spaces = {
  /** Every space, of any profile, in the user's order. */
  list: () => appLink.invoke<Array<SpaceEntry>>("spaces.list", {}),
  /** Adds one after every other, and answers with it. */
  create: (profile: string, space: NewSpace) => appLink.invoke<SpaceEntry>("spaces.create", { profile, space }),
  /** Changes what is given, and answers with the space as it is now. */
  update: (id: number, change: SpaceChange) => appLink.invoke<SpaceEntry>("spaces.update", { id, change }),
  /** Moves one to `index` among every space; past the last puts it last. */
  move: (id: number, index: number) => appLink.invoke<null>("spaces.move", { id, index }),
  /**
   * Fails for the app's last space, and when a page's "Leave site?" keeps
   * it; a profile can be left with none.
   */
  delete: (id: number) => appLink.invoke<null>("spaces.delete", { id }),
  /**
   * Shows a space's context menu at a point in the page; answers with what
   * is chosen, for the page to do.
   */
  menu: (x: number, y: number) => appLink.invoke<SpaceMenuChoice | null>("spaces.menu", { x, y }),
  /** The spaces changed, here or in another window: read them again. */
  onChanged: (listener: (value: null) => void) => appLink.on<null>("spaces.changed", listener)
};

export const splits = {
  /** The first tab's share, as the divider is dragged and once it is let go. */
  setRatio: (id: string, ratio: number, dragging: boolean) =>
    appLink.invoke<null>("splits.setRatio", { id, ratio, dragging })
};

export const tabSwitcher = {
  /**
   * Tab Switcher (Forward)'s key (1) or (Back)'s (-1), held or repeating:
   * opens the switcher, or moves its selection. The app hears it wherever
   * the keyboard is, in a tab's page too.
   */
  onStep: (listener: (value: number) => void) => appLink.on<number>("tabSwitcher.step", listener),
  /** The key's modifier was let go: the tab selected is shown. */
  onRelease: (listener: (value: null) => void) => appLink.on<null>("tabSwitcher.release", listener),
  /** Escape: it closes, and the active tab stays. */
  onCancel: (listener: (value: null) => void) => appLink.on<null>("tabSwitcher.cancel", listener),
  /**
   * The page closed it itself, before the modifier was let go: Escape is
   * the page's again.
   */
  closed: () => appLink.invoke<null>("tabSwitcher.closed", {})
};

export const tabs = {
  /**
   * The tabs of each of the window's Browsers, and none for its place in
   * front if that has no Browser and none on the way.
   */
  list: () => appLink.invoke<Array<BrowserTabs>>("tabs.list", {}),
  /** Hears one Browser's tabs again, as their structure or order changes. */
  onList: (listener: (value: BrowserTabs) => void) => appLink.on<BrowserTabs>("tabs.list", listener),
  /** Hears tabs whose fields changed. */
  onChanged: (listener: (value: TabsChanged) => void) => appLink.on<TabsChanged>("tabs.changed", listener),
  /** Hears another tab become active. */
  onActive: (listener: (value: ActiveChanged) => void) => appLink.on<ActiveChanged>("tabs.active", listener)
};

export const toast = {
  /** Null while none is showing; Chromium decides when each goes. */
  state: () => appLink.invoke<Toast | null>("toast.state", {}),
  onState: (listener: (value: Toast | null) => void) => appLink.on<Toast | null>("toast.state", listener),
  /** Its button, as Chrome's: it does what it says, and the toast goes. */
  press: (id: string) => appLink.invoke<null>("toast.press", { id }),
  /** Closes it before Chromium's time for it is up; `onState` follows. */
  close: (id: string) => appLink.invoke<null>("toast.close", { id })
};

export const updates = {
  /** Where the update is, for Settings. */
  info: () => appLink.invoke<UpdateInfo>("updates.info", {}),
  onInfoChanged: (listener: (value: UpdateInfo) => void) => appLink.on<UpdateInfo>("updates.infoChanged", listener),
  /** Checks for one now. */
  check: () => appLink.invoke<null>("updates.check", {}),
  /** Where the update is, as a window first reads it. */
  state: () => appLink.invoke<UpdateFirst>("updates.state", {}),
  onChanged: (listener: (value: UpdateShown) => void) => appLink.on<UpdateShown>("updates.changed", listener),
  /** Check for Updates… found an update: the card opens on it. */
  onOpen: (listener: (value: null) => void) => appLink.on<null>("updates.open", listener),
  /** "available": downloads it. */
  download: () => appLink.invoke<null>("updates.download", {}),
  /**
   * "ready": quits, installs it and opens the app again, keeping the
   * session. A page may hold the quit back.
   */
  restart: () => appLink.invoke<null>("updates.restart", {}),
  /** Done with the version just installed: its card goes, in every window. */
  dismiss: () => appLink.invoke<null>("updates.dismiss", {})
};

export const visualiser = {
  /**
   * Every window, its Browsers and their tabs, as they are now. The page
   * asks again and again, as no one message covers all that it shows.
   */
  windows: () => appLink.invoke<Array<VisualisedWindow>>("visualiser.windows", {})
};
